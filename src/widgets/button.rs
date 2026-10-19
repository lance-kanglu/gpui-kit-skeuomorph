//! 渐变描边按钮组件：逐实例持有按下 / 悬停状态，宿主 `cx.new` 一次即可。
//!
//! 组件自己就是视图实体，元素 id 取 [`ElementId::View`]，所以不需要再给 `key` ——
//! 同一页摆多少枚都不会撞。

use crate::geometry::RING_WIDTH;
use crate::gradient_outline::GradientOutlineSpec;
use crate::gradient_primary::GradientPrimarySpec;
use crate::widgets::child_id;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, Size,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 按钮的颜色来源。
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum GradientButtonKind {
    /// 中性款：固定色值，不随主题色变化。
    #[default]
    Neutral,
    /// 主要款：描边、填充与文字都由当前主题色现场推导。
    Primary,
}

/// 渐变描边按钮。
///
/// ```ignore
/// let save = cx.new(|_| {
///     GradientButton::new()
///         .primary()
///         .label("保存")
///         .on_click(|_, _, _| { /* ... */ })
/// });
/// div().child(save)
/// ```
///
/// 按下与悬停由组件自己记：内层 `Button` 在鼠标按下时会 `prevent_default()`，外层容器
/// 的 `active` 通道因此收不到，必须自己接鼠标事件；悬停也挂在外层，因为按钮自己的
/// `on_hover` 通道已被工具提示占用。
pub struct GradientButton {
    kind: GradientButtonKind,
    label: SharedString,
    icon: Option<IconName>,
    tooltip: Option<SharedString>,
    size: Size,
    disabled: bool,
    compact: bool,
    pressed: bool,
    hovered: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl Default for GradientButton {
    fn default() -> Self {
        Self::new()
    }
}

impl GradientButton {
    /// 新建一枚中性款按钮。
    pub fn new() -> Self {
        Self {
            kind: GradientButtonKind::Neutral,
            label: SharedString::default(),
            icon: None,
            tooltip: None,
            size: Size::Medium,
            disabled: false,
            compact: false,
            pressed: false,
            hovered: false,
            on_click: None,
        }
    }

    /// 换成主要款：颜色由当前主题色推导。
    pub fn primary(mut self) -> Self {
        self.kind = GradientButtonKind::Primary;
        self
    }

    /// 按钮文字。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 按钮图标；文字与图标可以同时给。
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 工具提示。
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// 四档尺寸之一。
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// 是否禁用。禁用后不接鼠标事件，颜色换成压暗规格。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 紧凑模式 (内边距更小，口径同组件的 `Button::compact`)。
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// 点击回调。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Render for GradientButton {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let radius = cx.theme().radius;
        let pressed = self.pressed && !self.disabled;
        let hovered = self.hovered && !self.disabled;

        let (ring, fill, hover, active, foreground) = match self.kind {
            GradientButtonKind::Neutral => {
                let spec = if self.disabled {
                    GradientOutlineSpec::disabled(dark)
                } else {
                    GradientOutlineSpec::normal(dark)
                };
                (
                    spec.ring_pair(pressed),
                    spec.fill,
                    spec.hover,
                    spec.active,
                    spec.foreground_for(pressed),
                )
            }
            GradientButtonKind::Primary => {
                let spec = if self.disabled {
                    GradientPrimarySpec::disabled(dark)
                } else {
                    GradientPrimarySpec::from_primary(cx.theme().primary, dark)
                };
                (
                    spec.ring_pair(pressed, hovered),
                    spec.fill,
                    spec.hover,
                    spec.active,
                    spec.foreground_for(pressed),
                )
            }
        };

        let view_id = ElementId::View(cx.entity_id());
        let mut button = Button::new(view_id.clone());
        if !self.label.is_empty() {
            button = button.label(self.label.clone());
        }
        if let Some(icon) = &self.icon {
            button = button.icon(icon.clone());
        }
        if let Some(tooltip) = &self.tooltip {
            button = button.tooltip(tooltip.clone());
        }
        if self.compact {
            button = button.compact();
        }
        let button = button
            .with_size(self.size)
            .rounded(ButtonRounded::Size(radius - px(RING_WIDTH)))
            .bg(fill)
            .text_color(foreground)
            .custom(
                ButtonCustomVariant::new(cx)
                    .color(fill)
                    .foreground(foreground)
                    .hover(hover)
                    .active(active),
            )
            .disabled(self.disabled);
        let button = match &self.on_click {
            Some(handler) => {
                let handler = handler.clone();
                button.on_click(move |event, window, cx| handler(event, window, cx))
            }
            None => button,
        };

        div()
            .id(child_id(&view_id, "ring"))
            .flex_shrink_0()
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
                // 在按钮外面松手时 on_mouse_up 收不到，用 on_mouse_up_out 兜住。
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.pressed {
                            this.pressed = false;
                            cx.notify();
                        }
                    }),
                )
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    if this.hovered != *hovered {
                        this.hovered = *hovered;
                        cx.notify();
                    }
                }))
            })
            .child(button)
    }
}
