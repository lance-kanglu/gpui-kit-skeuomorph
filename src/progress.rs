//! 主题色进度条与滑块：槽固定色，进度取主题色 brightness(0.93)，禁用档另换一套。
//!
//! 禁用档的进度色不是把主题色变淡，而是往禁用槽色混 62% —— 只减饱和得到的是「灰」
//! 不是「淡」，混色才保留色相并把明度拉到贴近槽。

use crate::color::{brightness, mix};
use gpui_kit::*;

/// 常态进度槽的固定底色：浅色 `#cccccc`。
pub const TRACK_LIGHT: u32 = 0xcccccc;
/// 常态进度槽的深色档 (与渐变描边按钮的深色描边下端同值)。
pub const TRACK_DARK: u32 = 0x303030;
/// 禁用档的进度槽：浅色 `#e5e5e5`。
pub const TRACK_DISABLED_LIGHT: u32 = 0xe5e5e5;
/// 禁用档进度槽的深色档。
pub const TRACK_DISABLED_DARK: u32 = 0x151515;
/// 常态进度色系数：主题色 `brightness(0.93)`。
pub const FILL_BRIGHTNESS: f32 = 0.93;
/// 禁用档进度色的混合比例：常态进度色往禁用槽色混 62%。
///
/// 比例调小更「像主题色」，调大更淡；判据用与槽的明度差 (`ΔL`)，浅色 0.16 ~ 0.21、
/// 深色 0.10 ~ 0.15 是「看得出同一根条、但明显退到背景里」的区间。
pub const DISABLED_MIX: f32 = 0.62;
/// 进度条高 (逻辑像素)：与滑块的槽同为 6px。
///
/// 组件那套进度条支持 4 / 6 / 8 / 12px 四档，这里统一用 6px，与滑块槽一致。
pub const BAR_HEIGHT: f32 = 6.;
/// 滑块轨道高 (逻辑像素)，与组件原生滑块同为 6px。
pub const SLIDER_HEIGHT: f32 = 6.;
/// 滑块圆头直径 (逻辑像素)，与组件原生滑块同为 16px。
pub const THUMB_SIZE: f32 = 16.;

/// 进度槽的颜色：常态浅 `#cccccc` / 深 `#303030`，禁用档浅 `#e5e5e5` / 深 `#151515`。
pub fn track_color(dark: bool, disabled: bool) -> Hsla {
    match (dark, disabled) {
        (true, true) => rgb(TRACK_DISABLED_DARK).into(),
        (true, false) => rgb(TRACK_DARK).into(),
        (false, true) => rgb(TRACK_DISABLED_LIGHT).into(),
        (false, false) => rgb(TRACK_LIGHT).into(),
    }
}

/// 常态进度色：主题色 `brightness(0.93)`，每次渲染现场推导，换调色板立即跟随。
pub fn fill_color(primary: Hsla) -> Hsla {
    brightness(primary, FILL_BRIGHTNESS)
}

/// 禁用档进度色：常态进度色往**禁用槽色**混 [`DISABLED_MIX`] —— 保留主题色的色相与
/// 一点彩度，同时把明度拉到贴近槽，读起来是「淡」而不是「灰」。
pub fn disabled_fill(primary: Hsla, track: Hsla) -> Hsla {
    mix(fill_color(primary), track, DISABLED_MIX)
}
