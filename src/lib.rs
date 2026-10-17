//! GPUI Kit 拟物样式的规格层。
//!
//! 本 crate 只放「样式规格」：颜色推导、尺寸口径与几何常量，全部是纯数据与纯函数 ——
//! 不碰 `Context`、不持有交互状态、不决定控件怎么画。展示与逐像素验证留在
//! `gpui-kit-demo` 里，消费方拿到规格之后自行决定怎么落到元素树上。
//!
//! 目前收录四套自创样式：
//!
//! | 模块 | 样式 | 一句话 |
//! | --- | --- | --- |
//! | [`gradient_outline`] | 渐变描边按钮 (中性) | 固定色值，浅色与深色各一套 |
//! | [`gradient_primary`] | 渐变描边按钮 (主要) | 全部由当前主题色按 brightness 现场推导 |
//! | [`double_border`] | 双层边框输入框 | 外层四边 1px + 内层上下各 1px |
//! | [`progress`] | 进度条与滑块 | 槽固定色，进度取主题色 brightness(0.93) |
//!
//! 另有三个公共件：[`color`] 是色值换算，[`geometry`] 是描边宽度、聚焦环与尺寸口径，
//! [`interaction`] 提供把按下 / 悬停搬出宿主视图的状态实体与渐变描边外壳。
//!
//! ```
//! use gpui_kit_skeuomorph::{GradientOutlineSpec, to_hex};
//!
//! let spec = GradientOutlineSpec::normal(false);
//! assert_eq!(to_hex(spec.fill), 0xfbfbfb);
//! ```

pub mod color;
pub mod double_border;
pub mod geometry;
pub mod gradient_outline;
pub mod gradient_primary;
pub mod interaction;
pub mod progress;
pub mod segmented;

pub use color::{brightness, foreground_on, mix, relative_luminance, to_hex, undim_text};
pub use double_border::DoubleBorderSpec;
pub use geometry::{
    FOCUS_HALO_INSET, FOCUS_HALO_WIDTH, RING_WIDTH, double_border_input_height, segment_font_px,
    segment_geometry,
};
pub use gradient_outline::GradientOutlineSpec;
pub use gradient_primary::GradientPrimarySpec;
pub use interaction::{GradientButtonState, gradient_shell};
pub use progress::{
    BAR_HEIGHT, DISABLED_MIX, FILL_BRIGHTNESS, SLIDER_HEIGHT, THUMB_SIZE, disabled_fill,
    fill_color, track_color,
};
pub use segmented::{SegmentedState, gradient_segmented};
