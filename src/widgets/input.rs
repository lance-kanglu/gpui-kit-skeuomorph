//! 双层边框输入框组件：外观由 [`DoubleBorderSpec`] 决定，输入与焦点都跟着绑定的
//! 输入状态走；单行 [`InputState`] 与多行 [`TextareaState`] 共用同一套外壳。
//!
//! 组件自己订阅输入框的 Focus / Blur，所以聚焦环会跟着重绘，宿主不用再维护一份聚焦
//! 状态。四道边框的层数与高度口径见 [`crate::double_border`] 与
//! [`crate::geometry::double_border_input_height`]。
//!
//! 右键菜单也由组件接管：原生菜单被顶掉，换成 GPUI 自绘的剪切 / 复制 / 粘贴 / 全选；
//! 禁用时文字色先反解组件的 50% 压暗，最终 glyph 落在规格色上。

use crate::color::undim_text;
use crate::double_border::DoubleBorderSpec;
use crate::geometry::{FOCUS_HALO_INSET, FOCUS_HALO_WIDTH, RING_WIDTH, double_border_input_height};
use crate::widgets::child_id;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, Size, WindowExt as _,
    input::{
        AnyInputState, Copy, Cut, Input, InputEvent, InputState, Paste, SelectAll, Textarea,
        TextareaState,
    },
    menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem},
    native_menu::NativeMenu,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 双层边框能包住的输入状态：单行 [`InputState`] 或多行 [`TextareaState`]。
///
/// 两者共用同一层外壳、同一套四道边框与同一个右键菜单，差别只在元素：单行按尺寸压
/// 高度，多行保留 `auto_grow` 的自动增高。
#[derive(Clone)]
pub enum DoubleBorderField {
    /// 单行输入。
    Input(Entity<InputState>),
    /// 多行文本。
    Textarea(Entity<TextareaState>),
}

impl From<Entity<InputState>> for DoubleBorderField {
    fn from(input: Entity<InputState>) -> Self {
        Self::Input(input)
    }
}

impl From<Entity<TextareaState>> for DoubleBorderField {
    fn from(textarea: Entity<TextareaState>) -> Self {
        Self::Textarea(textarea)
    }
}

impl DoubleBorderField {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match self {
            Self::Input(input) => input.read(cx).focus_handle(cx),
            Self::Textarea(textarea) => textarea.read(cx).focus_handle(cx),
        }
    }

    fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.focus_handle(cx).is_focused(window)
    }
}

/// 双层边框输入框。
///
/// ```ignore
/// let state = cx.new(|cx| InputState::new(window, cx).placeholder("路径"));
/// let field = cx.new(|cx| DoubleBorderInput::new(state.clone(), window, cx));
/// div().child(field)
/// ```
///
/// 多行把 `InputState` 换成 `TextareaState` 即可，构造方式不变：
///
/// ```ignore
/// let state = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 8));
/// let field = cx.new(|cx| DoubleBorderInput::new(state.clone(), window, cx));
/// ```
///
/// 根元素默认铺满父容器宽度；放在一行里时用 `flex_1` 的容器包一层。
pub struct DoubleBorderInput {
    field: DoubleBorderField,
    size: Size,
    disabled: bool,
    readonly: bool,
    fill_height: bool,
    focused: bool,
    map_input: Option<Rc<dyn Fn(Input) -> Input>>,
    _subscription: Subscription,
}

impl DoubleBorderInput {
    /// 绑定一个输入状态；聚焦环由组件自己订阅，宿主不必再维护聚焦状态。
    ///
    /// 收 `Entity<InputState>` 或 `Entity<TextareaState>`，两者都通过 `Into` 落到
    /// [`DoubleBorderField`] 上。
    pub fn new(
        field: impl Into<DoubleBorderField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = field.into();
        let focused = field.is_focused(window, cx);
        let subscription = match &field {
            DoubleBorderField::Input(input) => {
                cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                    this.sync_focus(event, cx);
                })
            }
            DoubleBorderField::Textarea(textarea) => {
                cx.subscribe(textarea, |this, _, event: &InputEvent, cx| {
                    this.sync_focus(event, cx);
                })
            }
        };
        Self {
            field,
            size: Size::Medium,
            disabled: false,
            readonly: false,
            fill_height: false,
            focused,
            map_input: None,
            _subscription: subscription,
        }
    }

    /// 四档尺寸之一 (默认 Medium)；多行只影响字号与内缩，不压自动增高的行数。
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// 对单行元素做额外配置：闭包在每次渲染时跑一次，可以挂 `cleanable` /
    /// `mask_toggle` / `prefix` / `suffix` 这类元素级选项。
    ///
    /// 多行元素没有这些选项，闭包不会执行。
    pub fn map_input(mut self, map: impl Fn(Input) -> Input + 'static) -> Self {
        self.map_input = Some(Rc::new(map));
        self
    }

    /// 是否禁用：换成压暗规格，输入框也不接鼠标与键盘。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 是否只读：仍可聚焦、选择与复制，但不接受编辑。
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// 让多行输入框撑满父容器高度；单行输入忽略。
    ///
    /// 多行默认按 `auto_grow` 的行数定高；调用这个后外壳与输入区都改成 `h_full`，
    /// 高度由外层容器决定。
    pub fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// 绑定的输入状态：单行取 `Input`，多行取 `Textarea`。
    pub fn field(&self) -> &DoubleBorderField {
        &self.field
    }

    /// 从外部切换禁用态，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    fn sync_focus(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        let focused = match event {
            InputEvent::Focus => true,
            InputEvent::Blur => false,
            _ => return,
        };
        if self.focused != focused {
            self.focused = focused;
            cx.notify();
        }
    }
}

/// 原生菜单的空实现：把组件默认的 OS 菜单顶掉 (空菜单不会被显示)。
fn no_native_context_menu(menu: NativeMenu, _: &mut Window, _: &mut App) -> NativeMenu {
    menu
}

/// 输入框的右键菜单：剪切 / 复制 / 粘贴 / 全选。
///
/// 用组件自带的 `ContextMenu` (GPUI 自绘) 而不是原生菜单，所以面板就是下拉菜单、
/// `Select`、`Combobox` 共用的那套 popover 表面，菜单项的左右内缩与字号也与它们一致。
///
/// 「粘贴」照组件的口径总可用 (可编辑时都给，不偷看剪贴板)；「剪切 / 复制」按当前聚焦
/// 输入框里有没有选中内容决定 —— 输入引擎在右键按下时就把焦点的输入登记好了，
/// `WindowExt::focused_input` 拿到的正是被点的那个框。
///
/// 菜单自己会抢走焦点，所以还要把动作目标 (`action_context`) 钉回那个输入框：`PopupMenu`
/// 在派发动作前会先聚焦这个句柄，再把动作按「当前焦点」发出去，输入框才收得到
/// (`Ctrl+C` 之类是输入框按自己的键上下文处理的)。
fn input_context_menu(
    menu: PopupMenu,
    readonly: bool,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let focused = window.focused_input(cx);
    let copyable = focused.as_ref().is_some_and(|state| match state {
        AnyInputState::Input(state) => !state.read(cx).selected_range().is_empty(),
        AnyInputState::Textarea(state) => !state.read(cx).selected_range().is_empty(),
        AnyInputState::Editor(state) => !state.read(cx).selected_range().is_empty(),
        AnyInputState::Otp(_) => false,
    });
    let menu = match focused.as_ref() {
        Some(state) => menu.action_context(state.focus_handle(cx)),
        None => menu,
    };

    menu.item(
        PopupMenuItem::new("剪切")
            .disabled(!copyable || readonly)
            .action(Box::new(Cut)),
    )
    .item(
        PopupMenuItem::new("复制")
            .disabled(!copyable)
            .action(Box::new(Copy)),
    )
    .item(
        PopupMenuItem::new("粘贴")
            .disabled(readonly)
            .action(Box::new(Paste)),
    )
    .separator()
    .item(PopupMenuItem::new("全选").action(Box::new(SelectAll)))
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
        // 禁用时组件会再压 50% 不透明度，先反解源色，让最终 glyph 落在规格值上。
        let foreground = if self.disabled {
            undim_text(spec.foreground, spec.fill)
        } else {
            spec.foreground
        };

        let fill_height = self.fill_height && matches!(self.field, DoubleBorderField::Textarea(_));
        let field = match &self.field {
            DoubleBorderField::Input(input) => {
                let input = Input::new(input)
                    .bordered(false)
                    .context_menu(no_native_context_menu)
                    .disabled(self.disabled)
                    .readonly(self.readonly)
                    .with_size(self.size)
                    .rounded(radius - px(RING_WIDTH * 2.))
                    .bg(spec.fill)
                    .px(px(8.))
                    .py(px(0.))
                    .border_b_1()
                    .border_color(spec.inner_bottom)
                    .text_color(foreground);
                let input = match &self.map_input {
                    Some(map) => map(input),
                    None => input,
                };
                // `Input` 自己有个 `h()` 写的是多行模式的高度字段，单行高度必须走 `Styled::h`。
                Styled::h(input, double_border_input_height(self.size)).into_any_element()
            }
            DoubleBorderField::Textarea(textarea) => {
                // 多行按 auto_grow 的行数定高，压高度会跟组件打架；下内边框照旧由元素自己画。
                Textarea::new(textarea)
                    .bordered(false)
                    .context_menu(no_native_context_menu)
                    .disabled(self.disabled)
                    .readonly(self.readonly)
                    .with_size(self.size)
                    .rounded(radius - px(RING_WIDTH * 2.))
                    .bg(spec.fill)
                    .border_b_1()
                    .border_color(spec.inner_bottom)
                    .text_color(foreground)
                    .when(fill_height, |this| this.h_full())
                    .into_any_element()
            }
        };

        div()
            .id(child_id(&view_id, "border"))
            .relative()
            .w_full()
            .when(fill_height, |this| this.h_full())
            .rounded(radius)
            .bg(spec.fill)
            .border_1()
            .border_color(spec.outer_for(focused))
            .context_menu({
                let readonly = self.readonly;
                move |menu, window, cx| input_context_menu(menu, readonly, window, cx)
            })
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
                    .when(fill_height, |this| this.h_full())
                    .rounded(radius - px(RING_WIDTH))
                    .border_t_1()
                    .border_color(spec.inner)
                    .child(field),
            )
    }
}
