//! 渐变描边下拉菜单组件：逐实例持有选中项与展开状态。
//!
//! 菜单展开期间描边保持按下态，而且必须单独记：单击的 `on_mouse_up` 早于菜单关闭到达，
//! 光靠指针按下状态会在菜单还开着时把描边弹回常态。

use crate::geometry::RING_WIDTH;
use crate::gradient_outline::GradientOutlineSpec;
use crate::widgets::child_id;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, Size,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
    menu::{DropdownMenu as _, PopupMenuItem},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 下拉面板那圈光环的宽度：`popover_style` 不用边框，而是在版面盒**之外**用
/// `spread_radius(1px)` 的阴影画一圈描边，所以面板画出来比它的版面盒宽 2px。
const MENU_RING: f32 = 1.;

/// 菜单项那一侧的水平内边距：列表内边距 4px + 菜单项内边距 8px。
const MENU_ITEM_PADDING: f32 = 12.;

/// 控件文字与菜单项文字各自相对「画出来的左缘」的左内缩：面板光环 1px + 菜单项内边距 12px。
///
/// 菜单项那一侧是定死的。控件这一侧是「描边 1px + 按钮左右内边距」，而 Sizable 的四档
/// 默认内边距各不相同 (4 / 8 / 10 / 12px)，所以按钮的内边距固定成 12px，让四档尺寸的
/// 文字都落在 13px 上，与菜单项文字对齐。
const MENU_TEXT_INSET: f32 = MENU_RING + MENU_ITEM_PADDING;

/// 选项文字能用的宽度 = 控件宽度 − 面板光环两侧 − 菜单项内边距两侧。
///
/// 选项文字要显式给出宽度才会被截断：菜单项那一行是组件自己的、没有 `min_w_0`，
/// 里面的文字比面板宽时会顶到面板外面去 (自动最小尺寸挡着不让收缩)。
const MENU_TEXT_WIDTH_OFFSET: f32 = 2. * MENU_RING + 2. * MENU_ITEM_PADDING;

/// 渐变描边下拉菜单。
///
/// ```ignore
/// let view = cx.new(|_| {
///     GradientSelect::new(px(220.), ["Rust", "Go", "TypeScript"])
///         .placeholder("选择语言")
///         .on_select(|index, _, _| { /* ... */ })
/// });
/// div().child(view)
/// ```
pub struct GradientSelect {
    options: Vec<SharedString>,
    placeholder: SharedString,
    width: Pixels,
    size: Size,
    disabled: bool,
    selected: Option<usize>,
    open: bool,
    pressed: bool,
    on_select: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl GradientSelect {
    /// 新建一枚下拉菜单；宽度是控件画出来的总宽 (菜单与它等宽)。
    pub fn new(width: Pixels, options: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self {
            options: options.into_iter().map(Into::into).collect(),
            placeholder: SharedString::default(),
            width,
            size: Size::Medium,
            disabled: false,
            selected: None,
            open: false,
            pressed: false,
            on_select: None,
        }
    }

    /// 未选择时显示的占位文字。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// 初始选中项。
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// 当前选中项下标；`None` 表示还没选过。
    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// 当前选中项的文字。
    pub fn selected_label(&self) -> Option<&SharedString> {
        self.selected.and_then(|index| self.options.get(index))
    }

    /// 从外部改选中项 (受控用法)，会触发重绘。
    pub fn set_selected(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.selected != Some(index) {
            self.selected = Some(index);
            cx.notify();
        }
    }

    /// 清掉选中项 (回到 placeholder)。
    pub fn clear_selected(&mut self, cx: &mut Context<Self>) {
        if self.selected.is_some() {
            self.selected = None;
            cx.notify();
        }
    }

    /// 从外部改控件宽度 (菜单与控件同宽)，会触发重绘。
    ///
    /// 宿主按窗口宽度算等分列时用这个：控件本身只在构造时收一次宽度，
    /// 窗口缩放或侧栏折叠后需要跟着改。
    pub fn set_width(&mut self, width: Pixels, cx: &mut Context<Self>) {
        if self.width != width {
            self.width = width;
            cx.notify();
        }
    }

    /// 从外部换一组选项；当前选中项越界时清空。
    ///
    /// 预设切换会换掉「编码速度 / 像素格式」的选项，用这个原地更新，
    /// 不必重建控件、也就不会丢焦点与展开状态。
    pub fn set_options(
        &mut self,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) {
        let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
        if self.options == options {
            return;
        }
        self.options = options;
        if self
            .selected
            .is_some_and(|index| index >= self.options.len())
        {
            self.selected = None;
        }
        cx.notify();
    }

    /// 从外部切换禁用态；禁用时收起已展开的菜单。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            if disabled {
                self.open = false;
            }
            cx.notify();
        }
    }

    /// 四档尺寸之一。
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// 是否禁用：禁用后不接菜单。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 选中项变化时的回调。
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Render for GradientSelect {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let spec = if self.disabled {
            GradientOutlineSpec::disabled(dark)
        } else {
            GradientOutlineSpec::normal(dark)
        };
        // 描边处于按下态的两个来源：鼠标按住，或菜单正开着。
        let pressed = !self.disabled && (self.pressed || self.open);
        let radius = cx.theme().radius;
        let foreground = spec.foreground_for(pressed);
        let ring = spec.ring_pair(pressed);
        let label: SharedString = self
            .selected
            .and_then(|index| self.options.get(index))
            .cloned()
            .unwrap_or_else(|| self.placeholder.clone());
        let view_id = ElementId::View(cx.entity_id());
        let width = self.width;

        let button = Button::new(view_id.clone())
            .label(label)
            // 向右的箭头由 Button 自己排 (justify_between)，取色跟随按钮文字色。
            .dropdown_caret(true)
            .w_full()
            .with_size(self.size)
            // 文字左内缩固定成 13px (含 1px 描边)，与菜单项文字对齐。
            .px(px(MENU_TEXT_INSET - RING_WIDTH))
            .rounded(ButtonRounded::Size(radius - px(RING_WIDTH)))
            .bg(if pressed { spec.active } else { spec.fill })
            .text_color(foreground)
            .custom(
                ButtonCustomVariant::new(cx)
                    .color(spec.fill)
                    .foreground(foreground)
                    .hover(spec.hover)
                    .active(spec.active),
            )
            .disabled(self.disabled);

        let trigger: AnyElement = if self.disabled {
            button.into_any_element()
        } else {
            let weak = cx.entity().downgrade();
            let open_weak = weak.clone();
            let handler = self.on_select.clone();
            let options = self.options.clone();
            // 面板的光环画在版面盒之外，内容区先减掉这两侧各 1px，画出来才与控件等宽。
            let menu_width = width - px(2. * MENU_RING);
            // 选项文字的可用宽度：面板内容区再减掉菜单项两侧的内边距。
            let label_width = width - px(MENU_TEXT_WIDTH_OFFSET);
            button
                .dropdown_menu(move |menu, _, _| {
                    let mut menu = menu.min_w(menu_width).max_w(menu_width);
                    for (index, option) in options.iter().enumerate() {
                        let weak = weak.clone();
                        let handler = handler.clone();
                        let option = option.clone();
                        menu = menu.item(
                            PopupMenuItem::element(move |_, _| {
                                div()
                                    .w(label_width)
                                    .min_w_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(option.clone())
                            })
                            .on_click(
                                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                    let handler = handler.clone();
                                    weak.update(cx, move |this, cx| {
                                        if this.selected != Some(index) {
                                            this.selected = Some(index);
                                            cx.notify();
                                        }
                                        if let Some(handler) = handler {
                                            handler(index, window, cx);
                                        }
                                    })
                                    .ok();
                                },
                            ),
                        );
                    }
                    menu
                })
                .on_open_change(move |open: &bool, _: &mut Window, cx: &mut App| {
                    let open = *open;
                    open_weak
                        .update(cx, |this, cx| {
                            if this.open != open {
                                this.open = open;
                                cx.notify();
                            }
                        })
                        .ok();
                })
                .into_any_element()
        };

        div()
            .id(child_id(&view_id, "ring"))
            .flex_shrink_0()
            .w(width)
            .rounded(radius)
            .p(px(RING_WIDTH))
            .bg(linear_gradient(
                0.,
                linear_color_stop(ring.0, 0.),
                linear_color_stop(ring.1, 1.),
            ))
            .when(!self.disabled, |this| {
                this.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if !this.pressed {
                            this.pressed = true;
                            cx.notify();
                        }
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.pressed {
                            this.pressed = false;
                            cx.notify();
                        }
                    }),
                )
                // 在控件外面松手时 on_mouse_up 收不到，用 on_mouse_up_out 兜住。
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.pressed {
                            this.pressed = false;
                            cx.notify();
                        }
                    }),
                )
            })
            .child(trigger)
    }
}
