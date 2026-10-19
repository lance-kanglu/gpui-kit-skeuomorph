//! GPUI Kit 的拟物样式层。
//!
//! 分成两层：**规格**是纯数据与纯函数 (颜色推导、尺寸口径、几何常量)，不碰 `Context`；
//! **控件件**把按下 / 悬停这类运行时状态搬出宿主视图，宿主只订阅状态实体来重绘。
//! 展示与逐像素验证留在 `gpui-kit-demo` 里。
//!
//! | 模块 | 内容 | 一句话 |
//! | --- | --- | --- |
//! | [`gradient_outline`] | 渐变描边按钮 (中性) | 固定色值，浅色与深色各一套 |
//! | [`gradient_primary`] | 渐变描边按钮 (主要) | 全部由当前主题色按 brightness 现场推导 |
//! | [`double_border`] | 双层边框输入框 | 外层四边 1px + 内层上下各 1px |
//! | [`choice`] | 选择控件 | 未激活固定色、激活取主题色、禁用压一档，含文字光学补偿 |
//! | [`progress`] | 进度条与滑块 | 槽固定色，进度取主题色 brightness(0.93) |
//! | [`interaction`] | 交互状态与外壳 | 按下 / 悬停 / 聚焦状态实体 + 渐变描边外壳 |
//! | [`segmented`] | 分段控件 | 整组共用一圈描边，选中 / 按下 / 焦点自记 |
//! | [`select`] | 渐变描边下拉菜单 | 触发控件同按钮，菜单与控件等宽对齐 |
//! | [`widgets`] | 逐实例组件 | 每枚控件一个视图实体，不需要 key，宿主 `cx.new` 即可 (按钮 / 分段 / 下拉 / 双层边框输入框 / 进度条 / 滑块 / 选择控件) |
//!
//! 另有两个公共件：[`color`] 是色值换算，[`geometry`] 是描边宽度、聚焦环与尺寸口径。
//!
//! ```
//! use gpui_kit_skeuomorph::{GradientOutlineSpec, to_hex};
//!
//! let spec = GradientOutlineSpec::normal(false);
//! assert_eq!(to_hex(spec.fill), 0xfbfbfb);
//! ```

pub mod choice;
pub mod color;
pub mod double_border;
pub mod geometry;
pub mod gradient_outline;
pub mod gradient_primary;
pub mod interaction;
pub mod progress;
pub mod segmented;
pub mod select;
pub mod widgets;

pub use choice::{
    ACTIVE_BRIGHTNESS, BOX, BOX_RADIUS_MAX, ChoiceSpec, DOT, SwitchThumb, THUMB,
    TRACK_HEIGHT, TRACK_WIDTH, TextNudge,
};
pub use color::{
    brightness, foreground_on, mix, perceptual_lightness, relative_luminance, tinted_surface,
    to_hex, undim_text,
};
pub use double_border::DoubleBorderSpec;
pub use geometry::{
    FOCUS_HALO_INSET, FOCUS_HALO_WIDTH, RING_WIDTH, double_border_input_height, segment_font_px,
    segment_geometry,
};
pub use gradient_outline::GradientOutlineSpec;
pub use gradient_primary::GradientPrimarySpec;
pub use interaction::{
    FocusState, GradientButtonState, HoverState, gradient_shell, track_focus,
};
pub use progress::{
    BAR_HEIGHT, DISABLED_MIX, FILL_BRIGHTNESS, SLIDER_HEIGHT, THUMB_SIZE, disabled_fill,
    fill_color, track_color,
};
pub use segmented::{SegmentedState, gradient_segmented};
pub use select::{GradientSelectState, gradient_select};
pub use widgets::{
    ChoiceCheckbox, ChoiceRadioGroup, ChoiceSwitch, DoubleBorderField, DoubleBorderInput,
    GradientButton, GradientButtonKind, GradientSegmented, GradientSelect, ThemeProgress,
    ThemeSlider, nudged_text,
};
