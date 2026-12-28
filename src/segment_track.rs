//! 分段控件的轨道规格：只描述未选中区域的底色与 1px 纯色边。
//!
//! 选中项的渐变描边、填充与前景继续用 [`crate::GradientOutlineSpec`]，与渐变描边按钮同源；
//! 悬停和按下的纯色反馈也直接取那套规格。禁用态的边线与底色同色，视觉上不显边；轨道没有阴影。

use gpui_kit::*;

/// 一套分段轨道颜色：浅色与深色各一套固定底色和边线。
#[derive(Clone, Copy)]
pub struct SegmentTrackSpec {
    /// 未选中区域的底色。
    pub fill: Hsla,
    /// 轨道最外圈的 1px 纯色边；禁用态与底色同色。
    pub border: Hsla,
}

impl SegmentTrackSpec {
    /// 常态：浅色底色 `#fafafa`、边线 `#e5e5e5`；深色底色 `#202020`、边线 `#353535`。
    pub fn normal(dark: bool) -> Self {
        if dark {
            Self {
                fill: rgb(0x202020).into(),
                border: rgb(0x353535).into(),
            }
        } else {
            Self {
                fill: rgb(0xfafafa).into(),
                border: rgb(0xe5e5e5).into(),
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
