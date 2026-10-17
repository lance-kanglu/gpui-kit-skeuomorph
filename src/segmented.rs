//! 分段控件：整组共用一圈 1px 渐变描边，段与段之间是自画的 1px 分隔线。
//!
//! 选中 / 按下 / 悬停三态都由自己写，规格复用 [`GradientOutlineSpec`]。整组共用一个
//! 焦点句柄，聚焦环画在整组外面 —— 分段套在内层的 `overflow_hidden` 里，环画在分段上
//! 会被裁掉。
//!
//! 两处只有实测才会发现的细节，代码里都标了原因：`track_focus` 的自动聚焦监听器不看
//! `event.button`，所以左键按下要自己 `prevent_default` 拦掉、右键才好把焦点交给整组；
//! `FocusHandle::tab_stop` 默认是 false，不显式打开就不进 Tab 序列。

use crate::geometry::{FOCUS_HALO_WIDTH, RING_WIDTH, segment_geometry};
use crate::gradient_outline::GradientOutlineSpec;
use gpui_kit::component::{ActiveTheme as _, GlobalState, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::HashMap;
use std::rc::Rc;

/// 分段控件的状态：每组的选中段、按下段与焦点句柄，按 `key` 区分。
///
/// 一个实体服务整页的分段控件。焦点句柄在第一次渲染该组时创建，整组共用一个，
/// 所以一组在 Tab 序列里只占一个停靠点。
#[derive(Default)]
pub struct SegmentedState {
    selected: HashMap<&'static str, usize>,
    pressed: HashMap<&'static str, usize>,
    focus: HashMap<&'static str, FocusHandle>,
}

impl SegmentedState {
    /// 新建一份空状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 该组当前选中的段，缺省是第一段。
    pub fn selected(&self, key: &'static str) -> usize {
        self.selected.get(key).copied().unwrap_or(0)
    }

    /// 直接指定该组选中的段，用于给控件设初值。
    pub fn set_selected(&mut self, key: &'static str, index: usize) {
        self.selected.insert(key, index);
    }

    /// 该组此刻是否持有焦点 (给页面做状态回显用)。
    pub fn is_focused(&self, key: &'static str, window: &Window) -> bool {
        self.focus
            .get(key)
            .is_some_and(|handle| handle.is_focused(window))
    }

    /// 取该组的焦点句柄，没有就建一个。
    fn focus_handle(&mut self, key: &'static str, cx: &mut Context<Self>) -> FocusHandle {
        self.focus
            .entry(key)
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    fn pressed(&self, key: &'static str) -> Option<usize> {
        self.pressed.get(key).copied()
    }

    fn press(&mut self, key: &'static str, index: usize) -> bool {
        if self.pressed.get(key).copied() == Some(index) {
            false
        } else {
            self.pressed.insert(key, index);
            true
        }
    }

    fn release(&mut self, key: &'static str, index: usize) -> bool {
        if self.pressed.get(key).copied() == Some(index) {
            self.pressed.remove(key);
            true
        } else {
            false
        }
    }

    fn select(&mut self, key: &'static str, index: usize) -> bool {
        if self.selected.get(key).copied() == Some(index) {
            false
        } else {
            self.selected.insert(key, index);
            true
        }
    }
}

/// 一档尺寸的字号，口径同 gpui-component 的 `StyleSized::button_text_size`。
///
/// 泛型是为了收下套了 `.id()` 之后的 `Stateful<Div>` —— `text_*` 都返回 `Self`。
fn segment_text_size<T: Styled>(element: T, size: Size) -> T {
    match size {
        Size::XSmall => element.text_xs(),
        Size::Small | Size::Medium => element.text_sm(),
        _ => element.text_base(),
    }
}

/// 画一组渐变描边分段控件。
///
/// `selected` 由调用方给：展示页那种自记账的用法传 `state.read(cx).selected(key)`，
/// 受控用法 (选中项还会被别的路径改掉) 传外壳自己的值。点击时组件先把选中段写回
/// `state`，再调用 `on_select`，所以两种用法共用一条路径。
///
/// `disabled` 为真时换成 [`GradientOutlineSpec::disabled`]：描边不再是渐变、填充与文字
/// 各压暗一档，并且不接鼠标事件、也不进焦点环。
pub fn gradient_segmented(
    state: &Entity<SegmentedState>,
    key: &'static str,
    options: &'static [&'static str],
    size: Size,
    disabled: bool,
    selected: usize,
    on_select: impl Fn(usize, &mut App) + 'static,
    window: &Window,
    cx: &mut App,
) -> AnyElement {
    let dark = cx.theme().mode.is_dark();
    let spec = if disabled {
        GradientOutlineSpec::disabled(dark)
    } else {
        GradientOutlineSpec::normal(dark)
    };
    let radius = cx.theme().radius;
    let inner_radius = radius - px(RING_WIDTH);
    // 与组件默认聚焦环同一套颜色：主题 ring 令牌 + 50% 透明度。
    let halo = cx.theme().ring.alpha(0.5);
    let (height, padding_x) = segment_geometry(size);
    let focus_handle = state.update(cx, |state, cx| state.focus_handle(key, cx));
    let focused = !disabled && focus_handle.is_focused(window);
    let pressed = state.read(cx).pressed(key);
    let last = options.len().saturating_sub(1);
    let weak = state.downgrade();
    let on_select: Rc<dyn Fn(usize, &mut App)> = Rc::new(on_select);

    let mut children: Vec<AnyElement> = Vec::new();
    for (ix, label) in options.iter().enumerate() {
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

        let is_selected = ix == selected;
        let is_pressed = pressed == Some(ix);
        // 两端的分段各自收外侧两角：`overflow_hidden` 只按矩形裁、不按圆角裁，方角会
        // 正好填满内层圆角让出来的那块缺口，换色之后就露出来了。
        let down = weak.clone();
        let up = weak.clone();
        let out = weak.clone();
        let right = weak.clone();
        let select = on_select.clone();
        let focus_for_click = focus_handle.clone();
        let segment = div()
            .id(ElementId::Name(format!("{key}-{ix}").into()))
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
            // 禁用：不接任何鼠标事件，右键聚焦也就无从谈起。
            .when(!disabled, |this| {
                this.cursor_pointer()
                    // 进 Tab 序列 (顺带 a11y 的 focusable 标记)。
                    .track_focus(&focus_handle)
                    // 右键把焦点交给整组。
                    .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                        focus_for_click.focus(window, cx);
                        right.update(cx, |_, cx| cx.notify()).ok();
                    })
                    // 选中的分段不再叠悬停色，免得把选中态冲淡。
                    .when(!is_selected, |this| {
                        this.hover(move |this| this.bg(spec.hover))
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        // 左键不聚焦：拦掉 `track_focus` 那个不看按键的自动聚焦
                        // (与组件 Button 的 "Avoid focus on mouse down." 同一招)。
                        // 右键不拦，所以右键仍然能把焦点交给整组。
                        window.prevent_default();
                        // 按下的按钮不该起窗级文字选择。
                        GlobalState::suppress_text_selection(cx);
                        down.update(cx, |state, cx| {
                            if state.press(key, ix) {
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        up.update(cx, |state, cx| {
                            state.release(key, ix);
                            state.select(key, ix);
                            cx.notify();
                        })
                        .ok();
                        select(ix, cx);
                    })
                    // 在分段外面松手时 on_mouse_up 收不到，用 on_mouse_up_out 兜住按下态。
                    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                        out.update(cx, |state, cx| {
                            if state.release(key, ix) {
                                cx.notify();
                            }
                        })
                        .ok();
                    })
            });

        children.push(
            segment_text_size(segment, size)
                .child(*label)
                .into_any_element(),
        );
    }

    div()
        .flex_shrink_0()
        .rounded(radius)
        .relative()
        .p(px(RING_WIDTH))
        // 禁用态的描边不再是渐变，上下端同色，直接铺一层纯色。
        .when(disabled, |this| this.bg(spec.ring_bottom))
        .when(!disabled, |this| {
            this.bg(linear_gradient(
                0.,
                linear_color_stop(spec.ring_bottom, 0.),
                linear_color_stop(spec.ring_top, 1.),
            ))
        })
        // 聚焦环画在整组外面：外层没有边框，内边距盒就是边框盒，所以往外让出
        // `FOCUS_HALO_WIDTH` 即可 (有 1px 边框的控件还要再补一个边框宽)。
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
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // 不用 `use super::*`：父模块的 `use gpui_kit::*` 会把 GPUI 的 `#[test]` 属性宏
    // 一起带进来，与内置 `#[test]` 撞名后递归展开。
    use crate::segmented::SegmentedState;

    #[test]
    fn selection_defaults_to_the_first_segment() {
        let mut state = SegmentedState::new();
        assert_eq!(state.selected("group"), 0);
        state.set_selected("group", 2);
        assert_eq!(state.selected("group"), 2);
        // 不同的组互不影响。
        assert_eq!(state.selected("other"), 0);
    }

    #[test]
    fn press_only_reacts_to_changes() {
        let mut state = SegmentedState::new();
        assert!(state.press("group", 1));
        assert!(!state.press("group", 1));
        assert_eq!(state.pressed("group"), Some(1));

        // 松开别的段不影响当前按下段。
        assert!(!state.release("group", 2));
        assert_eq!(state.pressed("group"), Some(1));

        assert!(state.release("group", 1));
        assert_eq!(state.pressed("group"), None);
        assert!(!state.release("group", 1));
    }
}
