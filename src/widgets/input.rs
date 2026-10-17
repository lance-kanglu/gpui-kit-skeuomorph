//! 双层边框输入框组件：外观由 [`DoubleBorderSpec`] 决定，输入与焦点都跟着绑定的
//! [`InputState`] 走。
//!
//! 组件自己订阅输入框的 Focus / Blur，所以聚焦环会跟着重绘，宿主不用再维护一份聚焦
//! 状态。四道边框的层数与高度口径见 [`crate::double_border`] 与
//! [`crate::geometry::double_border_input_height`]。

use crate::double_border::DoubleBorderSpec;
use crate::geometry::{FOCUS_HALO_INSET, FOCUS_HALO_WIDTH, RING_WIDTH, double_border_input_height};
use crate::widgets::child_id;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 双层边框输入框。
///
/// ```ignore
/// let state = cx.new(|cx| InputState::new(window, cx).placeholder("路径"));
/// let field = cx.new(|cx| DoubleBorderInput::new(state.clone(), window, cx));
/// div().child(field)
/// ```
///
/// 根元素默认铺满父容器宽度；放在一行里时用 `flex_1` 的容器包一层。
pub struct DoubleBorderInput {
    input: Entity<InputState>,
    size: Size,
    disabled: bool,
    focused: bool,
    _subscription: Subscription,
}

impl DoubleBorderInput {
    /// 绑定一个输入状态；聚焦环由组件自己订阅，宿主不必再维护聚焦状态。
    pub fn new(input: Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            let focused = match event {
                InputEvent::Focus => true,
                InputEvent::Blur => false,
                _ => return,
            };
            if this.focused != focused {
                this.focused = focused;
                cx.notify();
            }
        });
        Self {
            input,
            size: Size::Medium,
            disabled: false,
            focused,
            _subscription: subscription,
        }
    }

    /// 四档尺寸之一 (默认 Medium)。
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// 是否禁用：换成压暗规格，输入框也不接鼠标与键盘。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 绑定的输入状态。
    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }

    /// 从外部切换禁用态，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }
}

impl Render for DoubleBorderInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let spec = if self.disabled {
            DoubleBorderSpec::disabled(dark)
        } else {
            DoubleBorderSpec::normal(dark)
        };
        let radius = cx.theme().radius;
        let focused = self.focused && !self.disabled;
        let halo = cx.theme().ring.opacity(0.5);
        let view_id = ElementId::View(cx.entity_id());

        // 输入元素自己画下内边框：这道 1px 跟着元素的圆角走，总高也不会多出一行。
        let input = Input::new(&self.input)
            .bordered(false)
            .disabled(self.disabled)
            .with_size(self.size)
            .rounded(radius - px(RING_WIDTH * 2.))
            .bg(spec.fill)
            .px(px(8.))
            .py(px(0.))
            .border_b_1()
            .border_color(spec.inner_bottom)
            .text_color(spec.foreground);
        // `Input` 自己有个 `h()` 写的是多行模式的高度字段，单行高度必须走 `Styled::h`。
        let input = Styled::h(input, double_border_input_height(self.size));

        div()
            .id(child_id(&view_id, "border"))
            .relative()
            .w_full()
            .rounded(radius)
            .bg(spec.fill)
            .border_1()
            .border_color(spec.outer_for(focused))
            .when(focused, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(-px(FOCUS_HALO_INSET))
                        .left(-px(FOCUS_HALO_INSET))
                        .right(-px(FOCUS_HALO_INSET))
                        .bottom(-px(FOCUS_HALO_INSET))
                        .rounded(radius + px(FOCUS_HALO_WIDTH))
                        .border(px(FOCUS_HALO_WIDTH))
                        .border_color(halo),
                )
            })
            .child(
                div()
                    .rounded(radius - px(RING_WIDTH))
                    .border_t_1()
                    .border_color(spec.inner)
                    .child(input),
            )
    }
}
