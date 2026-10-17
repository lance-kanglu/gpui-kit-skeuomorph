//! 选择控件 (Checkbox / Switch / RadioGroup) 的色值、几何与**文字光学补偿**。
//!
//! 三枚控件共用一套规格，组件 (含交互) 在 [`crate::widgets`] 里。
//!
//! ## 色值
//!
//! | 状态 | 填充 | 1px 描边 |
//! | --- | --- | --- |
//! | 常态 · 未激活 | 浅 `#ffffff` / 深 `#151515` | 浅 `#cccccc` / 深 `#5d5d5d` |
//! | 常态 · 激活 | 主题色 `brightness(0.93)` | 与填充同色 |
//! | 禁用 · 未激活 | 浅 `#e5e5e5` / 深 `#191919` | 浅 `#cccccc` / 深 `#353535` |
//! | 禁用 · 激活 | 激活色往禁用填充色混 62% (共用 [`crate::progress::DISABLED_MIX`]) | 与填充同色 |
//!
//! 激活态里的符号 (对勾 / 圆点) 按填充的 WCAG 相对亮度选色：`< 0.2` 用白、否则近黑
//! `#1a1a1a`；禁用时各压一档 (`#e6e6e6` / `#333333`)。Switch 的滑块套「渐变描边按钮
//! (默认)」同款渐变边框，禁用时换成它的禁用规格 (两端同色，不再渐变)。
//!
//! ## 文字光学补偿 ([`TextNudge`])
//!
//! GPUI 的 `items_center` 居中的是文字的**行盒**，不是墨迹。CJK 字形没有西文那样的降部，
//! 墨迹在行盒里天然偏下：200% 缩放下实测 14px 标签的墨迹中心比行盒中心低 1 个物理像素
//! (0.5 逻辑像素)，12px 的行内小字低 2 个物理像素 (1 逻辑像素)——字号越小偏得越多。效果
//! 就是「标签看起来比左边的方框 / 开关矮了半个像素」，行内小字还要更明显。
//!
//! 组件用 `relative().top(-nudge)` 把行盒抬回来。`relative` 只改绘制位置：行高、点击
//! 区域、聚焦环都不受影响，图标与描边仍画在整数像素上，1px 的边框也不会发糊。
//!
//! 默认值 [`TextNudge::default`] 就是上面两个实测值 (0.5 / 1.0 逻辑像素)。这两个数依赖
//! **字体跟字号**：换掉主题的 `font_family` (比如不用系统默认 UI 字体) 后，墨迹在行盒里
//! 的相对位置会变，此时用组件上的 `.text_nudge(TextNudge { label, small })` 覆盖即可，
//! 单位是逻辑像素、往上抬为负。

use crate::color::{brightness, foreground_on, mix, relative_luminance};
use crate::gradient_outline::GradientOutlineSpec;
use crate::progress::DISABLED_MIX;
use gpui_kit::*;

/// 激活态的填充与描边：主题色的 `brightness(0.93)`，与进度条的进度色同一口径。
pub const ACTIVE_BRIGHTNESS: f32 = 0.93;

/// 复选方框与单选圆框的边长 (逻辑像素)：与组件 `Checkbox` 在 Medium 下同为 1rem。
pub const BOX: f32 = 16.;

/// 方框圆角的上限 (逻辑像素)：跟随主题半径，但不超过 4px，与组件的 Checkbox 同口径。
pub const BOX_RADIUS_MAX: Pixels = px(4.);

/// 单选圆点的直径 (逻辑像素)。
pub const DOT: f32 = 6.;

/// 开关轨道宽 (逻辑像素)。
pub const TRACK_WIDTH: f32 = 36.;

/// 开关轨道高 (逻辑像素)。
pub const TRACK_HEIGHT: f32 = 20.;

/// 开关滑块直径 (逻辑像素)：与轨道的差正好容下 1px 描边 + 1px 内边距。
pub const THUMB: f32 = 16.;

/// 文字光学补偿量 (逻辑像素)，见模块文档。
///
/// `label` 是 14px 标签的上抬量、`small` 是 12px 行内小字的上抬量；两者都按
/// `relative().top(-nudge)` 施加，所以值是正数、实际往上抬。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextNudge {
    /// 14px 标签的上抬量，默认 0.5 (200% 缩放下 1 物理像素)。
    pub label: Pixels,
    /// 12px 行内小字的上抬量，默认 1 (200% 缩放下 2 物理像素)。
    pub small: Pixels,
}

impl Default for TextNudge {
    fn default() -> Self {
        Self {
            label: px(0.5),
            small: px(1.),
        }
    }
}

/// 一枚选择控件的配色：未激活走固定规格色，激活取主题色推导，禁用再压一档。
#[derive(Clone, Copy)]
pub struct ChoiceSpec {
    /// 未激活的填充：浅 `#ffffff` / 深 `#151515`。
    pub fill: Hsla,
    /// 未激活的 1px 描边：浅 `#cccccc` / 深 `#5d5d5d`。
    pub border: Hsla,
    /// 激活的填充与描边：主题色 `brightness(0.93)`，两者同色。
    pub active: Hsla,
    /// 激活态里的符号 (对勾 / 圆点)：填充亮度 < 0.2 用白，否则近黑 `#1a1a1a`。
    pub symbol: Hsla,
    /// 聚焦环：`theme.ring` @ 50%，与其它自创样式同一来源。
    pub ring: Hsla,
    /// 禁用且未激活的填充：浅 `#e5e5e5` / 深 `#191919`。
    pub disabled_fill: Hsla,
    /// 禁用且未激活的描边：浅 `#cccccc` (与常态同)、深 `#353535`。
    pub disabled_border: Hsla,
    /// 禁用时的标签文字：浅 `#a1a1a1` / 深 `#595959`。
    pub disabled_foreground: Hsla,
    /// 禁用且激活的填充与描边：激活色往禁用填充色混 [`DISABLED_MIX`] (62%)。
    pub disabled_active: Hsla,
    /// 禁用激活态的符号：原本是白的换成 `#e6e6e6`，原本近黑的换成 `#333333`。
    pub disabled_symbol: Hsla,
}

impl ChoiceSpec {
    /// 按当前模式与主题色算出一整套色值。
    pub fn new(dark: bool, primary: Hsla, ring: Hsla) -> Self {
        let (fill, border, disabled_fill, disabled_border, disabled_foreground): (
            u32,
            u32,
            u32,
            u32,
            u32,
        ) = if dark {
            (0x151515, 0x5d5d5d, 0x191919, 0x353535, 0x595959)
        } else {
            (0xffffff, 0xcccccc, 0xe5e5e5, 0xcccccc, 0xa1a1a1)
        };
        let active = brightness(primary, ACTIVE_BRIGHTNESS);
        // 符号与它的禁用档按同一个亮度阈值成对取，换主题色时一起翻。
        let symbol_is_dark = relative_luminance(Rgba::from(active)) >= 0.2;
        Self {
            fill: rgb(fill).into(),
            border: rgb(border).into(),
            active,
            symbol: foreground_on(active),
            ring: ring.alpha(0.5),
            disabled_fill: rgb(disabled_fill).into(),
            disabled_border: rgb(disabled_border).into(),
            disabled_foreground: rgb(disabled_foreground).into(),
            // 与进度条的禁用档同一个式子：激活色往禁用槽色 (这里是禁用填充) 混 62%。
            disabled_active: mix(active, rgb(disabled_fill).into(), DISABLED_MIX),
            disabled_symbol: if symbol_is_dark {
                rgb(0x333333).into()
            } else {
                rgb(0xe6e6e6).into()
            },
        }
    }

    /// 当前状态下的 (填充, 描边)：激活时两者同色；禁用时未激活换成压暗那一档。
    pub fn current(&self, checked: bool, disabled: bool) -> (Hsla, Hsla) {
        match (checked, disabled) {
            (true, true) => (self.disabled_active, self.disabled_active),
            (true, false) => (self.active, self.active),
            (false, true) => (self.disabled_fill, self.disabled_border),
            (false, false) => (self.fill, self.border),
        }
    }

    /// 符号色：禁用激活态比常态压一档。
    pub fn symbol_for(&self, disabled: bool) -> Hsla {
        if disabled {
            self.disabled_symbol
        } else {
            self.symbol
        }
    }

    /// 激活填充的相对亮度：符号色就是按它选的 (阈值 0.2)。
    pub fn active_luminance(&self) -> f32 {
        relative_luminance(Rgba::from(self.active))
    }

    /// Switch 滑块的三件套 (渐变下端、渐变上端、内层填充)。
    ///
    /// 常态取「渐变描边按钮 (默认)」的渐变与填充；禁用换成它的禁用规格 (两端同色)。
    /// 只有「未激活 + 禁用 + 深色」例外：描边抬到 `#353535`，与轨道描边同色。
    pub fn thumb(&self, dark: bool, checked: bool, disabled: bool) -> SwitchThumb {
        if !disabled {
            let thumb = GradientOutlineSpec::normal(dark);
            return SwitchThumb {
                ring_bottom: thumb.ring_bottom,
                ring_top: thumb.ring_top,
                fill: thumb.fill,
            };
        }

        let thumb = GradientOutlineSpec::disabled(dark);
        if !checked && dark {
            let ring: Hsla = rgb(0x353535).into();
            return SwitchThumb {
                ring_bottom: ring,
                ring_top: ring,
                fill: thumb.fill,
            };
        }
        SwitchThumb {
            ring_bottom: thumb.ring_bottom,
            ring_top: thumb.ring_top,
            fill: thumb.fill,
        }
    }
}

/// Switch 滑块的配色：一圈 1px 渐变描边 + 内层填充。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchThumb {
    /// 渐变起点 (落在描边下端)。
    pub ring_bottom: Hsla,
    /// 渐变终点 (落在描边上端)。
    pub ring_top: Hsla,
    /// 内层填充。
    pub fill: Hsla,
}
