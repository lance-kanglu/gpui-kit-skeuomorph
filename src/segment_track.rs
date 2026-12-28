//! 分段控件的轨道底色规格：只描述未选中区域的表面。
//!
//! 选中项的渐变描边、填充与前景继续用 [`crate::GradientOutlineSpec`]，与渐变描边按钮同源；
//! 悬停和按下的纯色反馈也直接取那套规格。轨道没有边框和阴影。

use gpui_kit::*;

/// 一套分段轨道颜色：浅色与深色各一套固定底色。
#[derive(Clone, Copy)]
pub struct SegmentTrackSpec {
    /// 未选中区域的底色。
    pub fill: Hsla,
}

impl SegmentTrackSpec {
    /// 常态：浅色 `#fafafa`，深色 `#202020`。
    pub fn normal(dark: bool) -> Self {
        if dark {
            Self {
                fill: rgb(0x202020).into(),
            }
        } else {
            Self {
                fill: rgb(0xfafafa).into(),
            }
        }
    }

    /// 禁用：浅色 `#ebebeb`，深色 `#151515`。
    pub fn disabled(dark: bool) -> Self {
        if dark {
            Self {
                fill: rgb(0x151515).into(),
            }
        } else {
            Self {
                fill: rgb(0xebebeb).into(),
            }
        }
    }
}
