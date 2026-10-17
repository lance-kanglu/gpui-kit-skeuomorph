//! 渐变描边下拉菜单：触发控件沿用渐变描边按钮的规格，右侧带默认向下箭头，点开是单选菜单。
//!
//! 菜单与控件**等宽且左右对齐**：面板那圈光环画在版面盒之外 (两侧共 2px)，所以内容区按
//! `width - 2px` 给，画出来正好是 `width`；按钮的左右内边距固定成 12px，加上 1px 描边正好
//! 等于菜单项那 13px 的左内缩。
//!
//! 菜单展开期间描边要保持按下态，而且必须单独记：单击的 `on_mouse_up` 早于菜单关闭到达，
//! 光靠 [`GradientButtonState`] 里的按下态会在菜单还开着时把描边弹回常态。

use crate::geometry::RING_WIDTH;
use crate::gradient_outline::GradientOutlineSpec;
use crate::interaction::{GradientButtonState, gradient_shell};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Size, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
    menu::{DropdownMenu as _, PopupMenuItem},
};
use gpui_kit::*;
use std::collections::{HashMap, HashSet};

/// 下拉面板那圈光环的宽度：`popover_style` 不用边框，而是在版面盒**之外**用
/// `spread_radius(1px)` 的阴影画一圈描边，所以面板画出来比它的版面盒宽 2px。
pub(crate) const MENU_RING: f32 = 1.;

/// 菜单项那一侧的水平内边距：列表内边距 4px + 菜单项内边距 8px。
pub(crate) const MENU_ITEM_PADDING: f32 = 12.;

/// 控件文字与菜单项文字各自相对「画出来的左缘」的左内缩：面板光环 1px + 菜单项内边距 12px。
///
/// 菜单项那一侧是定死的。控件这一侧是「描边 1px + 按钮左右内边距」，而 Sizable 的四档
/// 默认内边距各不相同 (4 / 8 / 10 / 12px)，所以按钮的内边距固定成 12px，让四档尺寸的
/// 文字都落在 13px 上，与菜单项文字对齐。
pub(crate) const MENU_TEXT_INSET: f32 = MENU_RING + MENU_ITEM_PADDING;

/// 选项文字能用的宽度 = 控件宽度 − 面板光环两侧 − 菜单项内边距两侧。
///
/// 选项文字要显式给出宽度才会被截断：菜单项那一行是组件自己的、没有 `min_w_0`，
/// 里面的文字比面板宽时会顶到面板外面去 (自动最小尺寸挡着不让收缩)。
pub(crate) const MENU_TEXT_WIDTH_OFFSET: f32 = 2. * MENU_RING + 2. * MENU_ITEM_PADDING;

/// 渐变描边下拉菜单的状态：每枚控件选中的选项与菜单展开状态，按 `key` 区分。
#[derive(Default)]
pub struct GradientSelectState {
    selected: HashMap<&'static str, usize>,
    open: HashSet<&'static str>,
}

impl GradientSelectState {
    /// 新建一份空状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 该控件当前选中的选项下标；`None` 表示还没选过，控件上显示 placeholder。
    pub fn selected(&self, key: &'static str) -> Option<usize> {
        self.selected.get(key).copied()
    }

    /// 直接指定选中项，用于给控件设初值。
    pub fn set_selected(&mut self, key: &'static str, index: usize) {
        self.selected.insert(key, index);
    }

    /// 清掉选中项 (回到 placeholder)，返回原本是否有选中。
    pub fn clear_selected(&mut self, key: &'static str) -> bool {
        self.selected.remove(key).is_some()
    }

    /// 该控件的菜单此刻是否展开。
    pub fn is_open(&self, key: &'static str) -> bool {
        self.open.contains(key)
    }
}

/// 画一枚渐变描边下拉菜单。
///
/// `key` 同时是按钮 id、选中项与展开状态的键，同一页必须唯一。`disabled` 为真时按钮
/// 干脆不接菜单，点不开也不响应悬停。
///
/// 外壳复用 [`gradient_shell`]：按下 / 悬停的记账在 `buttons` 里，菜单展开状态在
/// `select` 里，两者任一成立都让描边停在按下态。
pub fn gradient_select(
    buttons: &Entity<GradientButtonState>,
    select: &Entity<GradientSelectState>,
    key: &'static str,
    options: &'static [&'static str],
    placeholder: &'static str,
    width: Pixels,
    size: Size,
    disabled: bool,
    cx: &mut App,
) -> AnyElement {
    let dark = cx.theme().mode.is_dark();
    let spec = if disabled {
        GradientOutlineSpec::disabled(dark)
    } else {
        GradientOutlineSpec::normal(dark)
    };
    let pressed = !disabled && (buttons.read(cx).is_pressed(key) || select.read(cx).is_open(key));
    let radius = cx.theme().radius;
    let foreground = spec.foreground_for(pressed);
    // 按下时上下端对调，与渐变描边按钮同一条规则。
    let ring = spec.ring_pair(pressed);
    let selected = select.read(cx).selected(key);
    let label: SharedString = selected
        .and_then(|index| options.get(index))
        .copied()
        .unwrap_or(placeholder)
        .into();

    let button = Button::new(key)
        .label(label)
        // 向右的箭头由 Button 自己排 (justify_between)，取色跟随按钮文字色。
        .dropdown_caret(true)
        .w_full()
        .with_size(size)
        // 文字左内缩固定成 13px (含 1px 描边)，与菜单项文字对齐；见 MENU_TEXT_INSET。
        .px(px(MENU_TEXT_INSET - RING_WIDTH))
        .rounded(ButtonRounded::Size(radius - px(RING_WIDTH)))
        // 填充与文字写在调用方，悬停 / 按下仍由变体提供。
        //
        // 填充要跟着 `pressed` 走：菜单展开时 Popover 会把触发按钮标成 selected，
        // 组件在 selected 分支里不再叠加 hover / active，变体的按下填充就上不来，
        // 只靠 `.bg(spec.fill)` 会让「已展开」看起来还是常态底色；按 pressed 直接
        // 取按下填充，展开态就与渐变描边按钮的按下态逐像素一致。
        .bg(if pressed { spec.active } else { spec.fill })
        .text_color(foreground)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(spec.fill)
                .foreground(foreground)
                .hover(spec.hover)
                .active(spec.active),
        )
        .disabled(disabled);

    let trigger: AnyElement = if disabled {
        button.into_any_element()
    } else {
        let entity = select.downgrade();
        let open_entity = entity.clone();
        // 面板的光环画在版面盒之外，内容区先减掉这两侧各 1px，画出来才与控件等宽。
        let menu_width = width - px(2. * MENU_RING);
        // 选项文字的可用宽度：面板内容区再减掉菜单项两侧的内边距。
        let label_width = width - px(MENU_TEXT_WIDTH_OFFSET);
        button
            .dropdown_menu(move |menu, _, _| {
                let mut menu = menu.min_w(menu_width).max_w(menu_width);
                for (index, option) in options.iter().enumerate() {
                    let entity = entity.clone();
                    let option: &'static str = option;
                    menu = menu.item(
                        // 选项文字自己渲染成一行带省略号的文字：面板宽度是钉死的
                        // (与控件等宽)，选项比 width 还宽时只在面板内截断，不会把
                        // 文字顶到面板外面去。这里的 div 不带 id，与组件自带的
                        // `PopupMenuItem::Item` 一样是纯文字节点，只有菜单项那一行
                        // 是交互元素 (无障碍名字由行内的文字给出)。
                        PopupMenuItem::element(move |_, _| {
                            div()
                                .w(label_width)
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(option)
                        })
                        .on_click(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                            entity
                                .update(cx, |state, cx| {
                                    if state.selected(key) != Some(index) {
                                        state.set_selected(key, index);
                                        cx.notify();
                                    }
                                })
                                .ok();
                        }),
                    );
                }
                menu
            })
            .on_open_change(move |open: &bool, _: &mut Window, cx: &mut App| {
                open_entity
                    .update(cx, |state, cx| {
                        let changed = if *open {
                            state.open.insert(key)
                        } else {
                            state.open.remove(key)
                        };
                        if changed {
                            cx.notify();
                        }
                    })
                    .ok();
            })
            .into_any_element()
    };

    // 外壳与单枚渐变描边按钮同源；控件比按钮宽，宽度写在外壳上。
    gradient_shell(buttons, key, ring, disabled, trigger, cx)
        .w(width)
        .into_any_element()
}
