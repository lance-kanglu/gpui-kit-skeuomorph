//! 分段控件组件：逐实例持有选中 / 按下 / 焦点状态。
//!
//! 外轮廓是带 1px 纯色边的中性圆角轨道，没有分隔线和阴影；常态选中格画一圈与渐变描边
//! 按钮同源的 1px 渐变描边，里面再铺不透明填充。选中格覆盖在轨道之上：上下和整组外侧各
//! 盖住 1px 轨道边线，避免选中描边与轨道边线并排出现。整组共用一个焦点句柄，聚焦环画在
//! 整组外面，分段区不能裁剪，否则覆盖出来的选中格和聚焦环都会被裁掉。键盘在整组上处理：
//! 左右 / 上下换选中项，Home / End 跳首尾；无障碍角色是 RadioGroup / RadioButton，选中态
//! 同时写进 toggled 与 selected。只有未选中项响应左键：悬停不改底色，按下时只做纯色反馈；
//! 选中项不显示手形光标、不进入按下态，也不会再次触发选中回调。右键仍可把焦点交给整组。

use crate::geometry::{
    FOCUS_HALO_WIDTH, RING_WIDTH, SEGMENT_TRACK_INSET, segment_geometry, segment_icon_px,
    segment_icon_width, segment_radii,
};
use crate::gradient_outline::GradientOutlineSpec;
use crate::segment_track::{SegmentTrackSpec, UNSELECTED_FOREGROUND_ALPHA};
use crate::widgets::child_id;
use gpui_kit::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, GlobalState, Icon, Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 一枚分段的内容：文字标签，或带无障碍名称的纯图标。
///
/// 纯图标项不显示 `label`，它只作为无障碍名称，也由 [`GradientSegmented::selected_label`] 返回。
#[derive(Clone)]
pub enum SegmentItem {
    /// 文字项。
    Text(SharedString),
    /// 纯图标项；`label` 是无障碍名称，不是可见文字。
    Icon {
        icon: Box<Icon>,
        label: SharedString,
    },
}

impl SegmentItem {
    /// 用文字标签建一枚文字项。
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self::Text(label.into())
    }

    /// 用图标和无障碍名称建一枚纯图标项。
    pub fn icon(icon: impl Into<Icon>, label: impl Into<SharedString>) -> Self {
        Self::Icon {
            icon: Box::new(icon.into()),
            label: label.into(),
        }
    }

    /// 这项的无障碍名称；文字项就是它的显示文字。
    pub fn accessible_label(&self) -> &SharedString {
        match self {
            Self::Text(label) | Self::Icon { label, .. } => label,
        }
    }

    fn is_icon_only(&self) -> bool {
        matches!(self, Self::Icon { .. })
    }
}

impl From<&str> for SegmentItem {
    fn from(label: &str) -> Self {
        Self::Text(label.into())
    }
}

impl From<String> for SegmentItem {
    fn from(label: String) -> Self {
        Self::Text(label.into())
    }
}

impl From<SharedString> for SegmentItem {
    fn from(label: SharedString) -> Self {
        Self::Text(label)
    }
}

/// 中性轨道、选中项渐变描边的分段控件。
///
/// ```ignore
/// let view = cx.new(|cx| {
///     GradientSegmented::new(cx, ["左", "中", "右"])
///         .selected(1)
///         .on_select(|index, _, _| { /* ... */ })
/// });
/// let media = cx.new(|cx| {
///     GradientSegmented::new(cx, [
///         SegmentItem::icon(gpui_kit::assets::IconName::Camera, "拍照"),
///         SegmentItem::icon(gpui_kit::assets::IconName::Video, "录像"),
///     ])
/// });
/// div().child(view)
/// ```
pub struct GradientSegmented {
    options: Vec<SegmentItem>,
    size: Size,
    disabled: bool,
    selected: usize,
    pressed: Option<usize>,
    focus: FocusHandle,
    on_select: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl GradientSegmented {
    /// 新建一组分段控件；`cx` 用来建整组共用的焦点句柄。
    pub fn new(
        cx: &mut Context<Self>,
        options: impl IntoIterator<Item = impl Into<SegmentItem>>,
    ) -> Self {
        Self {
            options: options.into_iter().map(Into::into).collect(),
            size: Size::Medium,
            disabled: false,
            selected: 0,
            pressed: None,
            // `FocusHandle::tab_stop` 默认是 false，不显式打开就不进 Tab 序列。
            focus: cx.focus_handle().tab_stop(true),
            on_select: None,
        }
    }

    /// 初始选中段 (缺省第一段)。
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// 当前选中段。
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// 当前选中段的文字或无障碍名称。
    pub fn selected_label(&self) -> Option<&SharedString> {
        self.options
            .get(self.selected)
            .map(SegmentItem::accessible_label)
    }

    /// 从外部改选中段 (受控用法)，会触发重绘。
    pub fn set_selected(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.selected != index || self.pressed.is_some() {
            self.selected = index;
            self.pressed = None;
            cx.notify();
        }
    }

    /// 四档尺寸之一。
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// 是否禁用：不接鼠标事件、也不进焦点环。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 选中段变化时的回调。
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// 选中第 `index` 段并通知宿主；越界的下标忽略。
    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.options.len() {
            return;
        }
        if self.selected != index || self.pressed.is_some() {
            self.selected = index;
            self.pressed = None;
            cx.notify();
        }
        if let Some(handler) = self.on_select.clone() {
            handler(index, window, cx);
        }
    }
}

/// 一档尺寸的字号，口径同 gpui-component 的 `StyleSized::button_text_size`。
fn segment_text_size<T: Styled>(element: T, size: Size) -> T {
    match size {
        Size::XSmall => element.text_xs(),
        Size::Small | Size::Medium => element.text_sm(),
        _ => element.text_base(),
    }
}

impl Render for GradientSegmented {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let spec = if self.disabled {
            GradientOutlineSpec::disabled(dark)
        } else {
            GradientOutlineSpec::normal(dark)
        };
        let track = if self.disabled {
            SegmentTrackSpec::disabled(dark)
        } else {
            SegmentTrackSpec::normal(dark)
        };
        let radius = cx.theme().radius;
        let (cell_radius, fill_radius) = segment_radii(radius);
        // 常态选中格覆盖到轨道外沿，外圈沿用轨道圆角，内层只收掉一圈渐变描边；
        // 禁用态不盖轨道，继续沿用原来的内嵌尺寸与圆角。
        let (selected_radius, selected_fill_radius) = if self.disabled {
            (cell_radius, fill_radius)
        } else {
            (radius, (radius - px(RING_WIDTH)).max(px(0.)))
        };
        let halo = cx.theme().ring.alpha(0.5);
        let (height, padding_x) = segment_geometry(self.size);
        let focused = !self.disabled && self.focus.is_focused(window);
        let view_id = ElementId::View(cx.entity_id());

        // 方向键在整组上处理：整组只有一个焦点停靠点，选中项跟着方向键走。
        // 带修饰键的方向键留给宿主 (例如 Ctrl + 方向键切分屏)，这里不消费。
        let key_down = cx.listener(|this, event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.number_of_modifiers() != 0 || this.options.is_empty() {
                return;
            }
            let count = this.options.len();
            let current = this.selected.min(count - 1);
            let next = match event.keystroke.key.as_str() {
                "left" | "up" => (current + count - 1) % count,
                "right" | "down" => (current + 1) % count,
                "home" => 0,
                "end" => count - 1,
                _ => return,
            };
            this.select(next, window, cx);
            cx.stop_propagation();
        });

        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, item) in self.options.iter().enumerate() {
            let is_selected = ix == self.selected;
            // 选中项不登记按下态；即使外部选区在按住期间发生变化，也不显示按下反馈。
            let is_pressed = !is_selected && self.pressed == Some(ix);
            let is_first = ix == 0;
            let is_last = ix + 1 == self.options.len();
            let icon_only = item.is_icon_only();
            let label = item.accessible_label().clone();
            let mut foreground = if is_pressed {
                spec.pressed_foreground
            } else {
                spec.foreground
            };
            // 未选中项比选中项弱一档；按下时换回按下前景，禁用态继续用禁用规格里的前景。
            if !is_selected && !self.disabled && !is_pressed {
                foreground = foreground.alpha(UNSELECTED_FOREGROUND_ALPHA);
            }
            // 选中项不再响应按下，描边始终是常态梯度。
            let (ring_bottom, ring_top) = spec.ring_pair(false);
            let segment = div()
                .id(child_id(&view_id, format!("segment-{ix}")))
                .role(Role::RadioButton)
                .aria_label(label.clone())
                .aria_toggled(if is_selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .aria_selected(is_selected)
                .flex()
                .items_center()
                .justify_center()
                .h(height)
                .rounded(cell_radius)
                .flex_shrink_0()
                .when(icon_only, |this| this.w(segment_icon_width(self.size)))
                .text_color(foreground)
                // 未选中格悬停不改底色，只在按下时画纯色反馈；轨道底色从下面透出来。
                .when(!is_selected && is_pressed, |this| this.bg(spec.active))
                .when(!self.disabled, |this| {
                    this
                        // 右键把焦点交给整组。
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|this, _, window, cx| {
                                this.focus.focus(window, cx);
                                cx.notify();
                            }),
                        )
                        .when(!is_selected, |this| {
                            this.cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, window, cx| {
                                        // 左键不聚焦：拦掉容器的 `track_focus` 那个不看按键的
                                        // 自动聚焦 (与组件 Button 的 "Avoid focus on mouse down."
                                        // 同一招)。右键不拦，所以右键仍然能把焦点交给整组。
                                        window.prevent_default();
                                        // 按下的按钮不该起窗级文字选择。
                                        GlobalState::suppress_text_selection(cx);
                                        if this.pressed != Some(ix) {
                                            this.pressed = Some(ix);
                                            cx.notify();
                                        }
                                    }),
                                )
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, window, cx| {
                                        this.pressed = None;
                                        this.select(ix, window, cx);
                                        // 按下态不管选中有没有变都要重绘一次。
                                        cx.notify();
                                    }),
                                )
                                // 在分段外面松手时 on_mouse_up 收不到，用 on_mouse_up_out 兜住按下态。
                                .on_mouse_up_out(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        if this.pressed == Some(ix) {
                                            this.pressed = None;
                                            cx.notify();
                                        }
                                    }),
                                )
                        })
                        .when(is_selected, |this| {
                            // 选中项理论上不需要再次点按：左键只拦住容器的聚焦与文字选择，
                            // 不显示手形光标，也不登记 pressed、不触发选中回调。
                            this.on_mouse_down(MouseButton::Left, |_, window, cx| {
                                window.prevent_default();
                                GlobalState::suppress_text_selection(cx);
                            })
                        })
                });

            let ring = div()
                .id(child_id(&view_id, format!("segment-{ix}-ring")))
                .absolute()
                // 常态选中格压住轨道边线：上下必盖，整组首尾再盖住外侧；禁用态不盖。
                .top(if self.disabled {
                    px(0.)
                } else {
                    -px(SEGMENT_TRACK_INSET)
                })
                .bottom(if self.disabled {
                    px(0.)
                } else {
                    -px(SEGMENT_TRACK_INSET)
                })
                .left(if !self.disabled && is_first {
                    -px(SEGMENT_TRACK_INSET)
                } else {
                    px(0.)
                })
                .right(if !self.disabled && is_last {
                    -px(SEGMENT_TRACK_INSET)
                } else {
                    px(0.)
                })
                .rounded(selected_radius)
                .p(px(RING_WIDTH))
                // 禁用时的描边和按钮一样退化为纯色。
                .when(self.disabled, |this| this.bg(spec.ring_bottom))
                .when(!self.disabled, |this| {
                    this.bg(linear_gradient(
                        0.,
                        linear_color_stop(ring_bottom, 0.),
                        linear_color_stop(ring_top, 1.),
                    ))
                })
                .child(
                    div()
                        .size_full()
                        .rounded(selected_fill_radius)
                        .bg(spec.fill),
                )
                // 让无头测试能核对选中覆盖层与轨道边线的相对位置；生产构建里是空操作。
                .test_support();
            let content = match item {
                SegmentItem::Text(_) => label.into_any_element(),
                SegmentItem::Icon { icon, .. } => icon
                    .as_ref()
                    .clone()
                    .with_size(px(segment_icon_px(self.size)))
                    .text_color(foreground)
                    .into_any_element(),
            };
            let content = div()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(fill_radius)
                .when(icon_only, |this| this.w_full())
                // 选中格改成绝对定位的覆盖层后，文字仍留在原来的格宽里，额外交出描边宽度。
                .when(!icon_only, |this| this.px(padding_x + px(RING_WIDTH)))
                .child(content);
            children.push(
                segment_text_size(segment, self.size)
                    .when(is_selected, |this| this.child(ring))
                    .child(content)
                    // 让无头测试能按 id 找到这一段的真实边界；生产构建里是空操作。
                    .test_support()
                    .into_any_element(),
            );
        }

        div()
            .id(child_id(&view_id, "root"))
            .role(Role::RadioGroup)
            .test_support()
            .flex_shrink_0()
            .rounded(radius)
            .relative()
            .p(px(SEGMENT_TRACK_INSET))
            .bg(track.fill)
            // 聚焦环画在整组外面：外层没有边框，内边距盒就是边框盒，所以往外让出
            // `FOCUS_HALO_WIDTH` 即可。
            .when(focused, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(-px(FOCUS_HALO_WIDTH))
                        .left(-px(FOCUS_HALO_WIDTH))
                        .right(-px(FOCUS_HALO_WIDTH))
                        .bottom(-px(FOCUS_HALO_WIDTH))
                        .rounded(radius + px(FOCUS_HALO_WIDTH))
                        .border(px(FOCUS_HALO_WIDTH))
                        .border_color(halo),
                )
            })
            // 轨道边线必须画成独立的下层：父级的 border 会压在子元素上面，选中覆盖层
            // 就盖不住底部渐变描边了。这个子层排在分段行之前，先铺轨道边线，再画分段。
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .rounded(radius)
                    .border(px(SEGMENT_TRACK_INSET))
                    .border_color(track.border),
            )
            .child(
                div()
                    .id(child_id(&view_id, "segments"))
                    .flex()
                    .flex_row()
                    .items_center()
                    // 不裁剪：选中格要覆盖到轨道边线之上，聚焦环也画在整组外面。
                    // 整组只登记一个焦点停靠点；分段自己不重复登记，免得一个组占
                    // 多个 Tab 位置，也免得共享句柄让每一段都显示成「已聚焦」。
                    .when(!self.disabled, |this| {
                        this.track_focus(&self.focus).on_key_down(key_down)
                    })
                    .children(children),
            )
    }
}
