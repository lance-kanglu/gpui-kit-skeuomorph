//! 分段控件组件：逐实例持有选中 / 按下 / 焦点状态。
//!
//! 整组共用一个焦点句柄，聚焦环画在整组外面 —— 分段套在内层的 `overflow_hidden` 里，
//! 环画在分段上会被裁掉。

use crate::geometry::{FOCUS_HALO_WIDTH, RING_WIDTH, segment_geometry};
use crate::gradient_outline::GradientOutlineSpec;
use crate::widgets::child_id;
use gpui_kit::component::{ActiveTheme as _, GlobalState, Size};
use gpui_kit::TestSupportExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 渐变描边分段控件。
///
/// ```ignore
/// let view = cx.new(|cx| {
///     GradientSegmented::new(cx, ["左", "中", "右"])
///         .selected(1)
///         .on_select(|index, _, _| { /* ... */ })
/// });
/// div().child(view)
/// ```
pub struct GradientSegmented {
    options: Vec<SharedString>,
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
        options: impl IntoIterator<Item = impl Into<SharedString>>,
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

    /// 当前选中段的文字。
    pub fn selected_label(&self) -> Option<&SharedString> {
        self.options.get(self.selected)
    }

    /// 从外部改选中段 (受控用法)，会触发重绘。
    pub fn set_selected(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.selected != index {
            self.selected = index;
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
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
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
        let radius = cx.theme().radius;
        let inner_radius = radius - px(RING_WIDTH);
        let halo = cx.theme().ring.alpha(0.5);
        let (height, padding_x) = segment_geometry(self.size);
        let focused = !self.disabled && self.focus.is_focused(window);
        let last = self.options.len().saturating_sub(1);
        let view_id = ElementId::View(cx.entity_id());

        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, label) in self.options.iter().enumerate() {
            if ix > 0 {
                children.push(
                    div()
                        .w(px(RING_WIDTH))
                        .h(height)
                        .flex_shrink_0()
                        .bg(spec.ring_top)
                        .into_any_element(),
                );
            }

            let is_selected = ix == self.selected;
            let is_pressed = self.pressed == Some(ix);
            let segment = div()
                .id(child_id(&view_id, format!("segment-{ix}")))
                .flex()
                .items_center()
                .justify_center()
                .h(height)
                .px(padding_x)
                .flex_shrink_0()
                .when(ix == 0, |this| {
                    this.rounded_tl(inner_radius).rounded_bl(inner_radius)
                })
                .when(ix == last, |this| {
                    this.rounded_tr(inner_radius).rounded_br(inner_radius)
                })
                .bg(if is_selected || is_pressed {
                    spec.active
                } else {
                    spec.fill
                })
                .text_color(if is_selected {
                    spec.pressed_foreground
                } else {
                    spec.foreground
                })
                .when(!self.disabled, |this| {
                    this.cursor_pointer()
                        // 进 Tab 序列 (顺带 a11y 的 focusable 标记)。
                        .track_focus(&self.focus)
                        // 右键把焦点交给整组。
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|this, _, window, cx| {
                                this.focus.focus(window, cx);
                                cx.notify();
                            }),
                        )
                        // 选中的分段不再叠悬停色，免得把选中态冲淡。
                        .when(!is_selected, |this| {
                            this.hover(move |this| this.bg(spec.hover))
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                // 左键不聚焦：拦掉 `track_focus` 那个不看按键的自动聚焦
                                // (与组件 Button 的 "Avoid focus on mouse down." 同一招)。
                                // 右键不拦，所以右键仍然能把焦点交给整组。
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
                                if this.selected != ix {
                                    this.selected = ix;
                                    cx.notify();
                                }
                                let handler = this.on_select.clone();
                                if let Some(handler) = handler {
                                    handler(ix, window, cx);
                                }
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
                });

            children.push(
                segment_text_size(segment, self.size)
                    .child(label.clone())
                    // 让无头测试能按 id 找到这一段的真实边界；生产构建里是空操作。
                    .test_support()
                    .into_any_element(),
            );
        }

        div()
            .id(child_id(&view_id, "root"))
            .flex_shrink_0()
            .rounded(radius)
            .relative()
            .p(px(RING_WIDTH))
            // 禁用态的描边不再是渐变，上下端同色，直接铺一层纯色。
            .when(self.disabled, |this| this.bg(spec.ring_bottom))
            .when(!self.disabled, |this| {
                this.bg(linear_gradient(
                    0.,
                    linear_color_stop(spec.ring_bottom, 0.),
                    linear_color_stop(spec.ring_top, 1.),
                ))
            })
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
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .rounded(inner_radius)
                    .overflow_hidden()
                    .bg(spec.fill)
                    .children(children),
            )
    }
}
