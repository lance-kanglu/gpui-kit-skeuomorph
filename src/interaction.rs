//! 交互状态实体：把「按下 / 悬停 / 聚焦」从宿主视图搬到控件自己身上。
//!
//! 渐变描边控件的外观由规格决定，但「此刻有没有被按住、有没有被悬停」是运行时状态。
//! 这些状态曾经散在宿主视图里、按字符串 key 记账，控件因此离不开宿主；本模块把它收进
//! 一个独立实体，[`gradient_shell`] 只依赖这个实体，宿主只需在它变化时重绘。

use crate::geometry::RING_WIDTH;
use gpui_kit::component::{ActiveTheme as _, input::InputEvent};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::HashSet;
use std::hash::Hash;

/// 渐变描边控件的交互状态：哪一枚正被按下、哪几枚正被悬停。
///
/// 一个实体可以服务同一页上的多枚控件，用 `key` 区分。悬停存成集合而不是单个值：
/// 指针从一枚移到另一枚时，两枚的状态在同一次布局检查里翻转，回调按树序先后到达
/// (先「进入新的」再「离开旧的」)，单值会被后到的离开事件清成 `None`。
#[derive(Default)]
pub struct GradientButtonState {
    pressed: Option<&'static str>,
    hovered: HashSet<&'static str>,
}

impl GradientButtonState {
    /// 新建一份空状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 这一枚此刻是否被按住。
    pub fn is_pressed(&self, key: &'static str) -> bool {
        self.pressed == Some(key)
    }

    /// 这一枚此刻是否被悬停。
    pub fn is_hovered(&self, key: &'static str) -> bool {
        self.hovered.contains(key)
    }

    /// 只有状态真的变了才返回 `true`，调用方据此决定要不要 `notify`。
    fn press(&mut self, key: &'static str) -> bool {
        if self.pressed == Some(key) {
            false
        } else {
            self.pressed = Some(key);
            true
        }
    }

    fn release(&mut self, key: &'static str) -> bool {
        if self.pressed == Some(key) {
            self.pressed = None;
            true
        } else {
            false
        }
    }

    fn set_hovered(&mut self, key: &'static str, hovered: bool) -> bool {
        let changed = if hovered {
            self.hovered.insert(key)
        } else {
            self.hovered.remove(key)
        };
        changed
    }
}

/// 渐变描边外壳：外层画 1px 渐变，内层元素由调用方给。
///
/// `ring` 是渐变的两端，按「起点落在下端、终点落在上端」给 —— GPUI 的 0° 渐变第一个
/// 色标在下端；调用方按规格与当前状态算好它，外壳只负责画。`disabled` 为真时不接鼠标
/// 事件，也不改变状态。
///
/// 按下与悬停都记在 `state` 上，宿主用 `cx.observe(&state, ..)` 订阅它来重绘：
///
/// ```ignore
/// let state = cx.new(|_| GradientButtonState::new());
/// cx.observe(&state, |_, _, cx| cx.notify());
/// ```
///
/// 按下态自己记的原因：内层按钮按下时会 `prevent_default()`，外层容器的 `active` 通道
/// 收不到，描边就不会变。悬停挂在外层而不是按钮上：按钮自己的 `on_hover` 通道已被工具
/// 提示占用，再挂一次会 panic；外层是按钮的祖先，命中测试里一样算悬停，还能覆盖 1px 描边。
pub fn gradient_shell(
    state: &Entity<GradientButtonState>,
    key: &'static str,
    ring: (Hsla, Hsla),
    disabled: bool,
    inner: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    let radius = cx.theme().radius;
    let weak = state.downgrade();

    div()
        // 悬停监听要求元素带 id；与内层自己的 id 区分开，避免混淆。
        .id(format!("{key}-ring"))
        .flex_shrink_0()
        .rounded(radius)
        .p(px(RING_WIDTH))
        .bg(linear_gradient(
            0.,
            linear_color_stop(ring.0, 0.),
            linear_color_stop(ring.1, 1.),
        ))
        .when(!disabled, |this| {
            let down = weak.clone();
            let up = weak.clone();
            let up_out = weak.clone();
            this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down.update(cx, |state, cx| {
                    if state.press(key) {
                        cx.notify();
                    }
                })
                .ok();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up.update(cx, |state, cx| {
                    if state.release(key) {
                        cx.notify();
                    }
                })
                .ok();
            })
            // 在按钮外面松手时 on_mouse_up 收不到，用 on_mouse_up_out 兜住，
            // 免得描边一直停在按下态。
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                up_out
                    .update(cx, |state, cx| {
                        if state.release(key) {
                            cx.notify();
                        }
                    })
                    .ok();
            })
            .on_hover(move |hovered: &bool, _, cx| {
                weak.update(cx, |state, cx| {
                    if state.set_hovered(key, *hovered) {
                        cx.notify();
                    }
                })
                .ok();
            })
        })
        .child(inner)
}

/// 聚焦状态：哪一枚控件正持有焦点。
///
/// 失焦只清掉自己的 key：指针在两枚输入框之间点击时，新控件的 Focus 可能先于旧控件的
/// Blur 到达，单值状态若被后到的 Blur 无条件清空，新焦点就会丢色。
#[derive(Default)]
pub struct FocusState {
    focused: Option<&'static str>,
}

impl FocusState {
    /// 新建一份空状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 这一枚此刻是否持有焦点。
    pub fn is_focused(&self, key: &'static str) -> bool {
        self.focused == Some(key)
    }

    fn focus(&mut self, key: &'static str) -> bool {
        if self.focused == Some(key) {
            false
        } else {
            self.focused = Some(key);
            true
        }
    }

    fn blur(&mut self, key: &'static str) -> bool {
        if self.focused == Some(key) {
            self.focused = None;
            true
        } else {
            false
        }
    }
}

/// 订阅一个输入状态的聚焦 / 失焦，把结果记进聚焦状态实体。
///
/// 返回的 `Subscription` 要交给宿主存活 (通常存进 `_subscriptions`)，丢掉就立刻取消订阅。
pub fn track_focus<T, H>(
    focus: &Entity<FocusState>,
    key: &'static str,
    input: &Entity<T>,
    cx: &mut Context<H>,
) -> Subscription
where
    T: EventEmitter<InputEvent> + 'static,
    H: 'static,
{
    let weak = focus.downgrade();
    cx.subscribe(input, move |_, _, event: &InputEvent, cx| {
        weak.update(cx, |state, cx| {
            let changed = match event {
                InputEvent::Focus => state.focus(key),
                InputEvent::Blur => state.blur(key),
                _ => false,
            };
            if changed {
                cx.notify();
            }
        })
        .ok();
    })
}

/// 悬停状态：记录哪些键正被悬停。
///
/// 键可以是任意可比较的值 —— 滑块圆头用 `(控件 key, 是否左端)`，同一根滑块的两个圆头
/// 才能各自独立地亮环。
pub struct HoverState<K> {
    hovered: HashSet<K>,
}

impl<K> Default for HoverState<K> {
    fn default() -> Self {
        Self {
            hovered: HashSet::new(),
        }
    }
}

impl<K> HoverState<K> {
    /// 新建一份空状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 这个键此刻是否被悬停。
    pub fn is_hovered(&self, key: &K) -> bool
    where
        K: Eq + Hash,
    {
        self.hovered.contains(key)
    }

    /// 设置悬停状态；只有真的变了才返回 `true`。
    pub fn set(&mut self, key: K, hovered: bool) -> bool
    where
        K: Eq + Hash,
    {
        if hovered {
            self.hovered.insert(key)
        } else {
            self.hovered.remove(&key)
        }
    }
}

#[cfg(test)]
mod tests {
    // 不用 `use super::*`：父模块的 `use gpui_kit::*` 会把 GPUI 的 `#[test]` 属性宏
    // 一起带进来，与内置 `#[test]` 撞名后递归展开。
    use crate::{FocusState, GradientButtonState, HoverState};

    #[test]
    fn press_and_release_only_react_to_changes() {
        let mut state = GradientButtonState::new();
        assert!(!state.is_pressed("a"));
        assert!(state.press("a"));
        // 重复按下同一枚不算变化，避免每次鼠标事件都触发重绘。
        assert!(!state.press("a"));
        assert!(!state.is_pressed("b"));

        // 换一枚按下：前一枚自动让位。
        assert!(state.press("b"));
        assert!(!state.is_pressed("a"));
        assert!(state.is_pressed("b"));

        // 松开不是当前按下的那枚：没有变化。
        assert!(!state.release("a"));
        assert!(state.is_pressed("b"));
        assert!(state.release("b"));
        assert!(!state.release("b"));
    }

    #[test]
    fn hover_is_tracked_as_a_set() {
        let mut state = GradientButtonState::new();
        assert!(state.set_hovered("a", true));
        assert!(!state.set_hovered("a", true));
        assert!(state.set_hovered("b", true));
        // 两枚同时悬停是正常状态：指针从一枚移到另一枚时，进入与离开会在同一次布局里翻转。
        assert!(state.is_hovered("a"));
        assert!(state.is_hovered("b"));

        assert!(state.set_hovered("a", false));
        assert!(!state.is_hovered("a"));
        assert!(state.is_hovered("b"));
    }

    #[test]
    fn focus_ignores_blur_from_another_control() {
        let mut state = FocusState::new();
        assert!(state.focus("a"));
        assert!(state.is_focused("a"));
        assert!(!state.focus("a"));

        // 新控件的 Focus 先到、旧控件的 Blur 后到：后到的 Blur 不能把新焦点清掉。
        assert!(state.focus("b"));
        assert!(!state.blur("a"));
        assert!(state.is_focused("b"));

        assert!(state.blur("b"));
        assert!(!state.is_focused("b"));
    }

    #[test]
    fn hover_state_keys_are_independent() {
        let mut state = HoverState::<(&'static str, bool)>::new();
        assert!(state.set(("slider", true), true));
        assert!(!state.set(("slider", true), true));
        assert!(state.set(("slider", false), true));
        // 同一根滑块的两个圆头各自独立。
        assert!(state.is_hovered(&("slider", true)));
        assert!(state.is_hovered(&("slider", false)));

        assert!(state.set(("slider", true), false));
        assert!(!state.is_hovered(&("slider", true)));
        assert!(state.is_hovered(&("slider", false)));
    }
}
