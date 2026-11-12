//! 选择控件组件：Checkbox、Switch 与 RadioGroup，规格在 [`crate::choice`]。
//!
//! 三枚控件都建在 `gpui_base` 的无样式原语上：选中值、键盘 (Tab / Enter / Space)、焦点与
//! 无障碍语义由原语提供，本模块只画外观 —— 方框、轨道、圆点、对勾与聚焦环都是自绘元素。
//!
//! 两个共同约定：
//!
//! - **左键只切换、不抢焦点**：按下时 `window.prevent_default()` 拦掉原语的自动聚焦
//!   (与组件 `Checkbox` 的 "Avoid focus on mouse down." 同一招)，要聚焦请按 Tab 或右键。
//! - **文字光学补偿**：标签与行内小字都按 [`crate::choice::TextNudge`] 上抬，详见那个
//!   类型的文档；组件上可用 `.text_nudge(..)` 覆盖。

use crate::choice::{
    BOX, BOX_RADIUS_MAX, ChoiceSpec, DOT, THUMB, TRACK_HEIGHT, TRACK_WIDTH, TextNudge,
};
use crate::geometry::{FOCUS_HALO_INSET, FOCUS_HALO_WIDTH, RING_WIDTH};
use crate::widgets::child_id;
use gpui_kit::base::{
    Checkbox as BaseCheckbox, CheckboxState, Radio as BaseRadio, RadioGroup as BaseRadioGroup,
    Switch as BaseSwitch,
};
use gpui_kit::component::{ActiveTheme as _, Icon, IconName};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 一行按补偿量上抬的文字 (颜色从父元素继承)。
///
/// 宿主自己渲染行内小字 (例如「当前：开」这样的读数) 时用它，补偿量与组件的标签同源，
/// 同一行里的文字才会落在同一条光学中线上。见 [`crate::choice::TextNudge`]。
pub fn nudged_text(text: impl Into<SharedString>, nudge: Pixels) -> AnyElement {
    div()
        .relative()
        .top(-nudge)
        .child(text.into())
        .into_any_element()
}

/// 聚焦环：2px、`theme.ring` @ 50%，绝对定位在控件外面，不参与布局。
///
/// 往外让出 `FOCUS_HALO_INSET` (环宽 2px + 控件自己的 1px 描边)，环的内缘贴住控件外缘；
/// `circle` 为真时画整圆 (开关轨道与单选圆框)，否则按方框圆角画。
fn halo(spec: &ChoiceSpec, circle: bool, radius: Pixels) -> AnyElement {
    div()
        .absolute()
        .top(-px(FOCUS_HALO_INSET))
        .left(-px(FOCUS_HALO_INSET))
        .right(-px(FOCUS_HALO_INSET))
        .bottom(-px(FOCUS_HALO_INSET))
        .map(|this| {
            if circle {
                this.rounded_full()
            } else {
                this.rounded(radius)
            }
        })
        .border(px(FOCUS_HALO_WIDTH))
        .border_color(spec.ring)
        .into_any_element()
}

/// 视图根元素的 id：子元素 (原语与控制件) 都从它派生出唯一 id。
fn view_id<T: 'static>(cx: &Context<T>) -> ElementId {
    ElementId::View(cx.entity_id())
}

/// 自创复选框：16px 方框 + 对勾，对勾颜色按激活填充的亮度选。
///
/// ```ignore
/// let view = cx.new(|cx| {
///     ChoiceCheckbox::new(cx)
///         .label("同意服务条款")
///         .checked(true)
///         .on_change(|checked, cx| println!("{checked}"))
/// });
/// div().child(view)
/// ```
pub struct ChoiceCheckbox {
    checked: bool,
    disabled: bool,
    label: SharedString,
    focus: FocusHandle,
    nudge: TextNudge,
    on_change: Option<Rc<dyn Fn(bool, &mut Context<Self>)>>,
}

impl ChoiceCheckbox {
    /// 新建一枚复选框；`cx` 用来建它自己的焦点句柄。
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            checked: false,
            disabled: false,
            label: SharedString::default(),
            focus: cx.focus_handle(),
            nudge: TextNudge::default(),
            on_change: None,
        }
    }

    /// 右侧标签。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 初始是否勾选。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// 是否禁用：禁用后不接鼠标与键盘、也不登记焦点。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 覆盖文字光学补偿量 (默认 [`TextNudge::default`])。
    pub fn text_nudge(mut self, nudge: TextNudge) -> Self {
        self.nudge = nudge;
        self
    }

    /// 当前是否勾选。
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// 从外部改勾选状态 (受控用法)，会触发重绘。
    pub fn set_checked(&mut self, checked: bool, cx: &mut Context<Self>) {
        if self.checked != checked {
            self.checked = checked;
            cx.notify();
        }
    }

    /// 运行时切换禁用态：禁用后不接鼠标与键盘、也不登记焦点，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// 勾选状态变化时的回调 (由组件自己改完状态后调用)。
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Context<Self>) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Render for ChoiceCheckbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let spec = ChoiceSpec::new(theme.mode.is_dark(), theme.primary, theme.ring);
        let radius = theme.radius.min(BOX_RADIUS_MAX);
        let foreground = theme.foreground;
        let (fill, border) = spec.current(self.checked, self.disabled);
        let symbol = spec.symbol_for(self.disabled);
        let focused = !self.disabled && self.focus.is_focused(window);
        let nudge = self.nudge.label;
        let checked = self.checked;
        let disabled = self.disabled;
        let label = self.label.clone();
        let handle = cx.entity();
        let focus = self.focus.clone();
        let view = view_id(cx);

        BaseCheckbox::new(child_id(&view, "control"))
            .checked(checked)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .when(!disabled, |this| {
                this.track_focus(&focus).on_change(
                    move |state: CheckboxState, _: &ClickEvent, _: &mut Window, cx: &mut App| {
                        handle.update(cx, |this, cx| {
                            this.checked = state == CheckboxState::Checked;
                            cx.notify();
                            if let Some(handler) = this.on_change.clone() {
                                handler(this.checked, cx);
                            }
                        });
                    },
                )
            })
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .text_color(if disabled {
                spec.disabled_foreground
            } else {
                foreground
            })
            // 左键只切换、不抢焦点 (与组件 Checkbox 同一做法)。右键不拦，可用来聚焦。
            .on_mouse_down(MouseButton::Left, |_, window, _| {
                window.prevent_default();
            })
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(BOX))
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .bg(fill)
                    .when(focused, |this| {
                        this.child(halo(&spec, false, radius + px(FOCUS_HALO_WIDTH)))
                    })
                    .when(checked, |this| {
                        this.child(Icon::new(IconName::Check).text_color(symbol).size(px(12.)))
                    }),
            )
            .child(nudged_text(label, nudge))
    }
}

/// 自创开关：轨道 36 × 20、滑块 16，滑块套「渐变描边按钮 (默认)」同款渐变边框。
///
/// 滑块不用绝对定位，靠轨道的 `justify_start` / `justify_end` 换边：轨道 1px 描边 +
/// 1px 内边距让内容盒正好是 32 × 16，两端各留 2px。
pub struct ChoiceSwitch {
    checked: bool,
    disabled: bool,
    label: SharedString,
    focus: FocusHandle,
    nudge: TextNudge,
    on_change: Option<Rc<dyn Fn(bool, &mut Context<Self>)>>,
}

impl ChoiceSwitch {
    /// 新建一枚开关；`cx` 用来建它自己的焦点句柄。
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            checked: false,
            disabled: false,
            label: SharedString::default(),
            focus: cx.focus_handle(),
            nudge: TextNudge::default(),
            on_change: None,
        }
    }

    /// 右侧标签。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 初始是否打开。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// 是否禁用：禁用后不接鼠标与键盘、也不登记焦点。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 覆盖文字光学补偿量 (默认 [`TextNudge::default`])。
    pub fn text_nudge(mut self, nudge: TextNudge) -> Self {
        self.nudge = nudge;
        self
    }

    /// 当前是否打开。
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// 从外部改开关状态 (受控用法)，会触发重绘。
    pub fn set_checked(&mut self, checked: bool, cx: &mut Context<Self>) {
        if self.checked != checked {
            self.checked = checked;
            cx.notify();
        }
    }

    /// 运行时切换禁用态：禁用后不接鼠标与键盘、也不登记焦点，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// 开关状态变化时的回调 (由组件自己改完状态后调用)。
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Context<Self>) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Render for ChoiceSwitch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.mode.is_dark();
        let spec = ChoiceSpec::new(dark, theme.primary, theme.ring);
        let foreground = theme.foreground;
        let (fill, border) = spec.current(self.checked, self.disabled);
        let thumb = spec.thumb(dark, self.checked, self.disabled);
        let focused = !self.disabled && self.focus.is_focused(window);
        let nudge = self.nudge.label;
        let checked = self.checked;
        let disabled = self.disabled;
        let label = self.label.clone();
        let handle = cx.entity();
        let focus = self.focus.clone();
        let view = view_id(cx);

        BaseSwitch::new(child_id(&view, "control"))
            .checked(checked)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .when(!disabled, |this| {
                this.track_focus(&focus).on_change(
                    move |next: bool, _: &ClickEvent, _: &mut Window, cx: &mut App| {
                        handle.update(cx, |this, cx| {
                            this.checked = next;
                            cx.notify();
                            if let Some(handler) = this.on_change.clone() {
                                handler(this.checked, cx);
                            }
                        });
                    },
                )
            })
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .text_color(if disabled {
                spec.disabled_foreground
            } else {
                foreground
            })
            // 左键只切换、不抢焦点；右键不拦，可用来聚焦。
            .on_mouse_down(MouseButton::Left, |_, window, _| {
                window.prevent_default();
            })
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .w(px(TRACK_WIDTH))
                    .h(px(TRACK_HEIGHT))
                    .rounded_full()
                    .border_1()
                    .border_color(border)
                    .bg(fill)
                    .p(px(1.))
                    .when(checked, |this| this.justify_end())
                    .when(!checked, |this| this.justify_start())
                    .when(focused, |this| this.child(halo(&spec, true, px(0.))))
                    .child(
                        // 外层铺渐变、内层缩小 1px 铺填充色 —— 那圈 1px 就是渐变描边。
                        div()
                            .flex_shrink_0()
                            .size(px(THUMB))
                            .rounded_full()
                            .p(px(RING_WIDTH))
                            .bg(linear_gradient(
                                // 0° 朝上，第一个色标落在下端，与渐变描边按钮同一画法。
                                0.,
                                linear_color_stop(thumb.ring_bottom, 0.),
                                linear_color_stop(thumb.ring_top, 1.),
                            ))
                            .child(div().size_full().rounded_full().bg(thumb.fill)),
                    ),
            )
            .child(nudged_text(label, nudge))
    }
}

/// 自创单选组：每个项前面一个 16px 圆框，选中的那枚画 6px 圆点。
///
/// 默认纵向排列；`.horizontal()` 改成一行，供窄窗口里的「算法 / 单位」这类短选项用。
/// 每个项各有自己的焦点停靠点。
pub struct ChoiceRadioGroup {
    options: Vec<SharedString>,
    selected: Option<usize>,
    disabled: bool,
    horizontal: bool,
    item_gap: Pixels,
    focus: Vec<FocusHandle>,
    nudge: TextNudge,
    on_change: Option<Rc<dyn Fn(usize, &mut Context<Self>)>>,
}

impl ChoiceRadioGroup {
    /// 新建一组单选；`cx` 用来给每个项建焦点句柄。
    pub fn new(
        cx: &mut Context<Self>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
        let focus = (0..options.len()).map(|_| cx.focus_handle()).collect();
        Self {
            options,
            selected: None,
            disabled: false,
            horizontal: false,
            item_gap: px(12.),
            focus,
            nudge: TextNudge::default(),
            on_change: None,
        }
    }

    /// 横向排布 (默认纵向)。
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// 选项之间的间距，默认 12px (与纵向的 `gap_3` 同口径)。
    pub fn item_gap(mut self, gap: Pixels) -> Self {
        self.item_gap = gap;
        self
    }

    /// 初始选中项。
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// 是否禁用：禁用后不接鼠标与键盘、也不登记焦点。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 覆盖文字光学补偿量 (默认 [`TextNudge::default`])。
    pub fn text_nudge(mut self, nudge: TextNudge) -> Self {
        self.nudge = nudge;
        self
    }

    /// 当前选中项。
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

    /// 从外部换整组选项 (受控用法)，会触发重绘。
    ///
    /// 焦点句柄按新长度补齐或截断；选中项越界时回到「未选中」，与新建时的口径一致。
    /// 给「选项文案随外部状态变」的宿主用 —— 例如校验和文件点名了列表里没有的算法，
    /// 最后一项要当场改名。
    pub fn set_options(
        &mut self,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) {
        let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
        let changed = self.options != options;
        self.options = options;
        self.focus
            .resize_with(self.options.len(), || cx.focus_handle());
        if self
            .selected
            .is_some_and(|index| index >= self.options.len())
        {
            self.selected = None;
        }
        if changed {
            cx.notify();
        }
    }

    /// 运行时切换禁用态：禁用后不接鼠标与键盘、也不登记焦点，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// 选中项变化时的回调 (由组件自己改完状态后调用)。
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Context<Self>) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Render for ChoiceRadioGroup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let spec = ChoiceSpec::new(theme.mode.is_dark(), theme.primary, theme.ring);
        let foreground = theme.foreground;
        let disabled = self.disabled;
        let selected = self.selected;
        let nudge = self.nudge.label;
        let text_color = if disabled {
            spec.disabled_foreground
        } else {
            foreground
        };
        let view = view_id(cx);

        let mut items: Vec<AnyElement> = Vec::with_capacity(self.options.len());
        for (ix, option) in self.options.iter().enumerate() {
            let checked = selected == Some(ix);
            let (fill, border) = spec.current(checked, disabled);
            let symbol = spec.symbol_for(disabled);
            let focused = !disabled
                && self
                    .focus
                    .get(ix)
                    .is_some_and(|focus| focus.is_focused(window));
            let focus = if disabled {
                None
            } else {
                self.focus.get(ix).cloned()
            };
            let handle = cx.entity();
            let option = option.clone();
            let label = option.clone();

            items.push(
                BaseRadio::new(child_id(&view, format!("option-{ix}")))
                    .checked(checked)
                    .disabled(disabled)
                    .accessibility_label(option)
                    .when_some(focus, |this, focus| {
                        this.track_focus(&focus).on_change(
                            move |next: bool, _: &ClickEvent, _: &mut Window, cx: &mut App| {
                                if !next {
                                    return;
                                }
                                handle.update(cx, |this, cx| {
                                    this.selected = Some(ix);
                                    cx.notify();
                                    if let Some(handler) = this.on_change.clone() {
                                        handler(ix, cx);
                                    }
                                });
                            },
                        )
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .text_color(text_color)
                    // 左键只切换、不抢焦点；右键不拦，可用来聚焦。
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        window.prevent_default();
                    })
                    .child(
                        div()
                            .relative()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(BOX))
                            .rounded_full()
                            .border_1()
                            .border_color(border)
                            .bg(fill)
                            .when(focused, |this| this.child(halo(&spec, true, px(0.))))
                            .when(checked, |this| {
                                this.child(div().size(px(DOT)).rounded_full().bg(symbol))
                            }),
                    )
                    .child(nudged_text(label, nudge))
                    .into_any_element(),
            );
        }

        BaseRadioGroup::new(child_id(&view, "group"))
            .axis(if self.horizontal {
                Axis::Horizontal
            } else {
                Axis::Vertical
            })
            .flex()
            .map(|this| {
                if self.horizontal {
                    this.flex_row().gap(self.item_gap)
                } else {
                    this.flex_col().gap(self.item_gap)
                }
            })
            .children(items)
    }
}
