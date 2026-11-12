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

    /// 当前有没有选中内容：决定剪切与复制能不能点。
    fn has_selection(&self, cx: &App) -> bool {
        match self {
            Self::Input(input) => !input.read(cx).selected_range().is_empty(),
            Self::Textarea(textarea) => !textarea.read(cx).selected_range().is_empty(),
        }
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
    /// 是否挂组件自带的自绘右键菜单；表格单元格由宿主统一生成菜单时要关掉。
    context_menu: bool,
    /// 覆盖规格里的文字色；`None` 表示用规格自身的值。
    text_color: Option<Hsla>,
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
            context_menu: true,
            text_color: None,
            map_input: None,
            _subscription: subscription,
        }
    }

    /// 覆盖输入区文字色；不给就用规格自己的前景色。
    ///
    /// 给「整框文字按状态变色」的宿主用：校验结果一致 / 部分一致 / 不一致分别落在
    /// success / warning / danger 上时，规格里那一个固定前景色不够用。背景、边框与
    /// 聚焦环不受影响，禁用态仍按规格压暗 (这里给的颜色会先按同一口径反解)。
    pub fn text_color(mut self, text_color: Hsla) -> Self {
        self.text_color = Some(text_color);
        self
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

    /// 关掉组件自带的自绘右键菜单。
    ///
    /// 给「外层已经挂了右键菜单」的宿主用，表格单元格就是这种：外层菜单打开时会先
    /// 抢走焦点，组件自带的菜单随后构建，`window.focused_input` 已经解析不到目标
    /// 输入框，菜单项点下去没有落点；两层菜单还会叠在一起，内层那份被压在外面。
    ///
    /// 关掉之后由宿主用 [`Self::context_menu_for`] 生成同一套菜单项。
    pub fn without_context_menu(mut self) -> Self {
        self.context_menu = false;
        self
    }

    /// 以本输入框为目标构造剪切 / 复制 / 粘贴 / 全选菜单。
    ///
    /// 与自带菜单的差别只在目标解析：这里把动作落点直接钉在这个输入框上，不经过
    /// `window.focused_input`，所以外层菜单先拿走焦点也不影响；禁用态仍按本输入框
    /// 当前的选区与 `readonly` 算，口径与自带菜单一致。
    pub fn context_menu_for(&self, menu: PopupMenu, cx: &mut App) -> PopupMenu {
        menu_items(
            menu,
            self.field.has_selection(cx),
            self.readonly,
            Some(self.field.focus_handle(cx)),
        )
    }

    /// 从外部切换禁用态，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// 从外部换文字色，会触发重绘；`None` 回到规格自己的前景色。
    pub fn set_text_color(&mut self, text_color: Option<Hsla>, cx: &mut Context<Self>) {
        if self.text_color != text_color {
            self.text_color = text_color;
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

/// 输入框右键菜单里的四个菜单项：剪切 / 复制 / 粘贴 / 全选。
///
/// 用组件自带的 `ContextMenu` (GPUI 自绘) 而不是原生菜单，所以面板就是下拉菜单、
/// `Select`、`Combobox` 共用的那套 popover 表面，菜单项的左右内缩与字号也与它们一致。
///
/// 菜单项挂的是输入框在键盘上用的那套动作，所以派发前必须先把动作落点 (`action_context`)
/// 钉到目标输入框上：`PopupMenu` 会先聚焦这个句柄，再按「当前焦点」把动作发出去，
/// 输入框才收得到 (`Ctrl+C` 之类是输入框按自己的键上下文处理的)。
fn menu_items(
    menu: PopupMenu,
    copyable: bool,
    readonly: bool,
    target: Option<FocusHandle>,
) -> PopupMenu {
    let menu = match target {
        Some(handle) => menu.action_context(handle),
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

/// 组件自带菜单：目标从「当前聚焦的输入」反查。
///
/// 「粘贴」照组件的口径总可用 (可编辑时都给，不偷看剪贴板)；「剪切 / 复制」按聚焦
/// 输入框里有没有选中内容决定。宿主自己挂了外层右键菜单时 (表格单元格) 不要再走这里 ——
/// 那时焦点已经被外层拿走，反查会落空，改用 [`DoubleBorderInput::context_menu_for`]。
fn input_context_menu(
    menu: PopupMenu,
    readonly: bool,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let focused = window.focused_input(cx);
    let copyable = focused
        .as_ref()
        .is_some_and(|state| match state {
            AnyInputState::Input(state) => !state.read(cx).selected_range().is_empty(),
            AnyInputState::Textarea(state) => !state.read(cx).selected_range().is_empty(),
            AnyInputState::Editor(state) => !state.read(cx).selected_range().is_empty(),
            AnyInputState::Otp(_) => false,
        });
    let target = focused.as_ref().map(|state| state.focus_handle(cx));
    menu_items(menu, copyable, readonly, target)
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
        let context_menu = self.context_menu;
        let readonly = self.readonly;
        let halo = cx.theme().ring.opacity(0.5);
        let view_id = ElementId::View(cx.entity_id());
        // 禁用时组件会再压 50% 不透明度，先反解源色，让最终 glyph 落在规格值上。
        let base = self.text_color.unwrap_or(spec.foreground);
        let foreground = if self.disabled {
            undim_text(base, spec.fill)
        } else {
            base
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

        // 自绘菜单会改变元素类型 (`ContextMenu<Stateful<Div>>`)，`.when()` 要求闭包
        // 返回同一类型，所以先建元素、再按开关决定要不要包这一层。
        let element = div()
            .id(child_id(&view_id, "border"))
            .relative()
            .w_full()
            .when(fill_height, |this| this.h_full())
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
                    .when(fill_height, |this| this.h_full())
                    .rounded(radius - px(RING_WIDTH))
                    .border_t_1()
                    .border_color(spec.inner)
                    .child(field),
            );

        if context_menu {
            element
                .context_menu(move |menu, window, cx| {
                    input_context_menu(menu, readonly, window, cx)
                })
                .into_any_element()
        } else {
            element.into_any_element()
        }
    }
}
