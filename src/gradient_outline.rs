//! 渐变描边按钮 (中性款)：外层 1px 渐变描边 + 固定底色填充，浅色与深色各一套固定色值。
//!
//! 这套规格不随主题色变化 —— 换 `primary` 调色板不影响它，所以适合做「默认」档按钮。
//! 画法是「外层容器画渐变 → 留 1px 内边距当描边 → 内层按钮压不透明底色」，本模块只管
//! 色值，结构与交互在消费方。

use gpui_kit::*;

/// 一套渐变描边按钮的颜色规格。
#[derive(Clone, Copy)]
pub struct GradientOutlineSpec {
    /// 渐变起点，落在描边下端。
    pub ring_bottom: Hsla,
    /// 渐变终点，落在描边上端。
    pub ring_top: Hsla,
    /// 按下时描边下端的颜色 (上端取 `ring_bottom`，也就是上下端对调)。
    pub pressed_ring_bottom: Hsla,
    /// 按钮填充。
    pub fill: Hsla,
    /// 文字色。
    pub foreground: Hsla,
    /// 按下时的文字色。
    pub pressed_foreground: Hsla,
    /// 悬停填充。
    pub hover: Hsla,
    /// 按下填充。
    pub active: Hsla,
}

impl GradientOutlineSpec {
    /// 常态：浅色描边由下往上 `#cccccc` → `#e5e5e5`、填充 `#fbfbfb`；深色描边
    /// `#303030` → `#353535`、填充 `#2d2d2d`。按下时下端换成 `#cecece` (浅) /
    /// `#323232` (深)，上端一律取常态下端。
    ///
    /// 深色里未指定的三处按原生 default 的走向推断：文字取深色主题前景 `#fafafa`；
    /// 悬停与按下填充沿用浅色的级差 (填充 − 0x0b、再 − 0x08) 反向变亮，与原生深色下
    /// hover / active 逐级变亮一致。
    pub fn normal(dark: bool) -> Self {
        if dark {
            Self {
                ring_bottom: rgb(0x303030).into(),
                ring_top: rgb(0x353535).into(),
                pressed_ring_bottom: rgb(0x323232).into(),
                fill: rgb(0x2d2d2d).into(),
                foreground: rgb(0xfafafa).into(),
                pressed_foreground: rgb(0xcecece).into(),
                hover: rgb(0x383838).into(),
                active: rgb(0x404040).into(),
            }
        } else {
            Self {
                ring_bottom: rgb(0xcccccc).into(),
                ring_top: rgb(0xe5e5e5).into(),
                pressed_ring_bottom: rgb(0xcecece).into(),
                fill: rgb(0xfbfbfb).into(),
                foreground: rgb(0x333333).into(),
                pressed_foreground: rgb(0x5d5d5d).into(),
                hover: rgb(0xf0f0f0).into(),
                active: rgb(0xe8e8e8).into(),
            }
        }
    }

    /// 禁用：描边上下端同色 (浅 `#ebebeb`、深 `#232323`，不再是渐变)；填充浅色保持
    /// `#fbfbfb`、深色压暗到 `#191919`；文字浅色 `#a1a1a1`、深色 `#595959`。
    ///
    /// 禁用态按不下去，所以「按下」那一组取值直接跟随常态 / 填充，消费方照常渲染即可。
    pub fn disabled(dark: bool) -> Self {
        let (ring_bottom, ring_top, fill, foreground): (Hsla, Hsla, Hsla, Hsla) = if dark {
            (
                rgb(0x232323).into(),
                rgb(0x232323).into(),
                rgb(0x191919).into(),
                rgb(0x595959).into(),
            )
        } else {
            (
                rgb(0xebebeb).into(),
                rgb(0xebebeb).into(),
                rgb(0xfbfbfb).into(),
                rgb(0xa1a1a1).into(),
            )
        };
        Self {
            ring_bottom,
            ring_top,
            pressed_ring_bottom: ring_bottom,
            fill,
            foreground,
            pressed_foreground: foreground,
            hover: fill,
            active: fill,
        }
    }

    /// 常态下某一状态的描边两端点：`pressed` 为真时上下端对调，与按钮的按下规则一致。
    ///
    /// 返回值按「渐变起点、渐变终点」排，因为 GPUI 的 0° 渐变第一个色标落在下端。
    pub fn ring_pair(&self, pressed: bool) -> (Hsla, Hsla) {
        if pressed {
            (self.pressed_ring_bottom, self.ring_bottom)
        } else {
            (self.ring_bottom, self.ring_top)
        }
    }

    /// 某一状态下的文字色：按下时换成压暗一档的 `pressed_foreground`。
    pub fn foreground_for(&self, pressed: bool) -> Hsla {
        if pressed {
            self.pressed_foreground
        } else {
            self.foreground
        }
    }
}
