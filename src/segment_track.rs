//! 分段控件的轨道规格：只描述未选中区域的底色与 1px 纯色边。
//!
//! 选中项的渐变描边、填充与前景继续用 [`crate::GradientOutlineSpec`]，与渐变描边按钮同源；
//! 悬停和按下的纯色反馈也直接取那套规格。未选中项的前景统一乘上
//! [`UNSELECTED_FOREGROUND_ALPHA`]，比选中项弱一档，但仍明显强于禁用前景。
//! 未选中区域的底色与边线分别乘上 [`UNSELECTED_FILL_ALPHA`] 与 [`UNSELECTED_BORDER_ALPHA`]，
//! 透出宿主背景；禁用态不乘透明度，边线与底色同色，视觉上不显边；轨道没有阴影。

use gpui_kit::*;

/// 未选中项前景 (文字与图标) 的不透明度：介于正常前景与禁用前景之间，不随明暗主题变化。
pub const UNSELECTED_FOREGROUND_ALPHA: f32 = 0.7;

/// 未选中区域底色的不透明度：透出宿主背景一档，不随明暗主题变化；
/// 禁用态的轨道不乘这个值。
pub const UNSELECTED_FILL_ALPHA: f32 = 0.7;

/// 未选中区域边线的不透明度：与底色同为 70% 不透明度，不随明暗主题变化；
/// 禁用态的轨道不乘这个值。
pub const UNSELECTED_BORDER_ALPHA: f32 = 0.7;

/// 一套分段轨道颜色：浅色与深色各一套固定底色和边线。
#[derive(Clone, Copy)]
pub struct SegmentTrackSpec {
    /// 未选中区域的底色。
    pub fill: Hsla,
    /// 轨道最外圈的 1px 纯色边；禁用态与底色同色。
    pub border: Hsla,
}

impl SegmentTrackSpec {
    /// 常态：浅色底色 `#e8e8e8`、边线 `#e4e4e4`；深色底色 `#202020`、边线 `#363636`。
    /// 底色与边线分别乘上 [`UNSELECTED_FILL_ALPHA`] 与 [`UNSELECTED_BORDER_ALPHA`]
    /// (均为 70% 不透明度)。
    pub fn normal(dark: bool) -> Self {
        if dark {
            Self {
                fill: Hsla::from(rgb(0x202020)).alpha(UNSELECTED_FILL_ALPHA),
                border: Hsla::from(rgb(0x363636)).alpha(UNSELECTED_BORDER_ALPHA),
            }
        } else {
            Self {
                fill: Hsla::from(rgb(0xe8e8e8)).alpha(UNSELECTED_FILL_ALPHA),
                border: Hsla::from(rgb(0xe4e4e4)).alpha(UNSELECTED_BORDER_ALPHA),
            }
        }
    }

    /// 禁用：浅色 `#ebebeb`，深色 `#151515`；边线与底色同色，保持原来的无显边外观。
    pub fn disabled(dark: bool) -> Self {
        if dark {
            Self {
                fill: rgb(0x151515).into(),
                border: rgb(0x151515).into(),
            }
        } else {
            Self {
                fill: rgb(0xebebeb).into(),
                border: rgb(0xebebeb).into(),
            }
        }
    }
}
