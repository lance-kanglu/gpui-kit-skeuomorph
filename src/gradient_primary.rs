//! 渐变描边按钮 (主要款)：结构同中性款，颜色全部由当前主题色现场推导。
//!
//! 常态、悬停与按下的描边各一套系数且都分明暗；填充的悬停与按下两个模式统一；
//! 文字色按填充色的 WCAG 相对亮度二选一，按下时再压暗一档。

use crate::color::{brightness, foreground_on};
use crate::gradient_outline::GradientOutlineSpec;
use gpui_kit::*;

/// 主要款渐变描边的颜色规格：全部由当前主题色按 CSS brightness 现场推导。
#[derive(Clone, Copy)]
pub struct GradientPrimarySpec {
    /// 描边下端：brightness(0.67) (浅) / (0.72) (深)。
    pub ring_bottom: Hsla,
    /// 描边上端：brightness(0.93) (浅) / (0.98) (深)。
    pub ring_top: Hsla,
    /// 悬停时描边下端：brightness(0.70) (浅) / (0.75) (深)。
    pub hover_ring_bottom: Hsla,
    /// 悬停时描边上端：brightness(1.02) (浅) / (1.07) (深)。
    pub hover_ring_top: Hsla,
    /// 按下时描边下端：brightness(0.70) (浅) / (0.75) (深)。
    pub pressed_ring_bottom: Hsla,
    /// 按下时描边上端：brightness(0.67) (浅) / (0.72) (深)。
    pub pressed_ring_top: Hsla,
    /// 填充：brightness(0.90)，不分明暗。
    pub fill: Hsla,
    /// 悬停填充：brightness(1.05)，不分明暗。
    pub hover: Hsla,
    /// 按下填充：brightness(0.80)，不分明暗。
    pub active: Hsla,
    /// 文字：按填充色的 WCAG 相对亮度二选一，悬停时保持不变。
    pub foreground: Hsla,
    /// 按下时的文字色：白字档压到 `#e6e6e6`，近黑字档压到 `#333333`。
    pub pressed_foreground: Hsla,
}

impl GradientPrimarySpec {
    /// 从当前主题色推导一套规格。
    pub fn from_primary(primary: Hsla, dark: bool) -> Self {
        let fill = brightness(primary, 0.90);
        let (foreground, pressed_foreground) = foregrounds_on(fill);
        Self {
            ring_bottom: brightness(primary, if dark { 0.72 } else { 0.67 }),
            ring_top: brightness(primary, if dark { 0.98 } else { 0.93 }),
            hover_ring_bottom: brightness(primary, if dark { 0.75 } else { 0.70 }),
            hover_ring_top: brightness(primary, if dark { 1.07 } else { 1.02 }),
            pressed_ring_bottom: brightness(primary, if dark { 0.75 } else { 0.70 }),
            pressed_ring_top: brightness(primary, if dark { 0.72 } else { 0.67 }),
            hover: brightness(primary, 1.05),
            active: brightness(primary, 0.80),
            foreground,
            pressed_foreground,
            fill,
        }
    }

    /// 禁用：复用中性款的压暗规格，整枚按钮不再携带主题色。
    ///
    /// 禁用态悬停与按下都取不到，所以「悬停 / 按下」那几组直接等于常态描边。
    pub fn disabled(dark: bool) -> Self {
        let neutral = GradientOutlineSpec::disabled(dark);
        Self {
            ring_bottom: neutral.ring_bottom,
            ring_top: neutral.ring_top,
            hover_ring_bottom: neutral.ring_bottom,
            hover_ring_top: neutral.ring_top,
            pressed_ring_bottom: neutral.pressed_ring_bottom,
            pressed_ring_top: neutral.ring_top,
            fill: neutral.fill,
            hover: neutral.fill,
            active: neutral.fill,
            foreground: neutral.foreground,
            pressed_foreground: neutral.pressed_foreground,
        }
    }

    /// 某一状态的描边两端点 (渐变起点、渐变终点)。
    ///
    /// 按下优先于悬停：按住不放时描边停在按下规格。
    pub fn ring_pair(&self, pressed: bool, hovered: bool) -> (Hsla, Hsla) {
        if pressed {
            (self.pressed_ring_bottom, self.pressed_ring_top)
        } else if hovered {
            (self.hover_ring_bottom, self.hover_ring_top)
        } else {
            (self.ring_bottom, self.ring_top)
        }
    }

    /// 某一状态下的文字色：按下时压暗一档。
    pub fn foreground_for(&self, pressed: bool) -> Hsla {
        if pressed {
            self.pressed_foreground
        } else {
            self.foreground
        }
    }
}

/// 填充色上的文字色：WCAG 相对亮度 < 0.2 配 `#ffffff`，否则配 `#1a1a1a`；
/// 按下时白字档压到 `#e6e6e6`，近黑字档压到 `#333333`。
fn foregrounds_on(fill: Hsla) -> (Hsla, Hsla) {
    let normal = foreground_on(fill);
    let pressed: Hsla = if crate::color::relative_luminance(Rgba::from(fill)) < 0.2 {
        rgb(0xe6e6e6).into()
    } else {
        rgb(0x333333).into()
    };
    (normal, pressed)
}
