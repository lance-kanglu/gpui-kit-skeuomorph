//! 几何口径：描边宽度、聚焦环偏移与各控件的尺寸推导。
//!
//! 这些数值不是随手取的，而是「同一行控件要对齐」倒推出来的代价 —— 改动前先看
//! 各条注释里的算式与实测结论。

use gpui_kit::component::Size;
use gpui_kit::*;

/// 描边宽度 (逻辑像素)：渐变描边按钮、渐变描边下拉菜单与双层边框输入框共用，都是 1px。
pub const RING_WIDTH: f32 = 1.;

/// 聚焦环向外露出的宽度 (逻辑像素)：自创样式聚焦时都在外面补这么一圈 `theme.ring` @ 50%。
///
/// 组件自带的聚焦环是 3px，最里面 1px 会被控件自己的边框或描边压住，露在外面的正好是
/// 这 2px，所以自创样式也取 2px，聚焦时的观感才与原生控件一致。
///
/// 画法是绝对定位一个 `border(FOCUS_HALO_WIDTH)` 的子元素，向外让出
/// `FOCUS_HALO_WIDTH + 自己边框的宽度` —— 绝对定位以**内边距盒**为参照，外层没有边框时
/// 内边距盒就是边框盒；有 1px 边框的控件还得再补一个边框宽 (见 [`FOCUS_HALO_INSET`])。
pub const FOCUS_HALO_WIDTH: f32 = 2.;

/// 自带 1px 边框的控件画聚焦环时要额外让出的偏移：`FOCUS_HALO_WIDTH + RING_WIDTH`。
pub const FOCUS_HALO_INSET: f32 = FOCUS_HALO_WIDTH + RING_WIDTH;

/// 分段控件轨道到分段格的留白 (逻辑像素)：外层上下左右各缩进 1px，选中格自己再留 1px 渐变环。
///
/// 这样组件总高 = 段高 + 两侧轨道留白 = 原口径的段高 + 外环 1px × 2，与同尺寸渐变描边按钮齐平。
pub const SEGMENT_TRACK_INSET: f32 = 1.;

/// 分段控件一档尺寸的几何：段高与左右内边距。
///
/// 口径与 gpui-component 的按钮一致 (见 `button.rs`)：XSmall `h_5` (20) + `px_1`、
/// Small `h_6` (24) + `px_2`、Medium `h_8` (32) + `px_2p5`、Large 只到 `h_8` (32) + `px_3`。
///
/// 注意 **Large 与 Medium 的段高相同**：组件的按钮正常高度封顶在 `h_8`，两者只差字号与
/// 内边距 —— 这与双层边框输入框那边 Large 是 `h_11` (44px) 不是一回事，输入框与按钮
/// 本来就是两套尺寸表。
pub fn segment_geometry(size: Size) -> (Pixels, Pixels) {
    match size {
        Size::XSmall => (px(20.), px(4.)),
        Size::Small => (px(24.), px(8.)),
        Size::Medium => (px(32.), px(10.)),
        Size::Large => (px(32.), px(12.)),
        // 自定义高度跟着组件按钮的口径走：横向内边距取高度的 0.2。
        Size::Size(height) => (height, height * 0.2),
    }
}

/// 分段控件一档尺寸的字号 (逻辑像素)，口径同 gpui-component 的 `button_text_size`。
pub fn segment_font_px(size: Size) -> f32 {
    match size {
        Size::XSmall => 12.,
        Size::Small | Size::Medium => 14.,
        _ => 16.,
    }
}

/// 分段控件纯图标项的图标边长 (逻辑像素)：比同档字号大 2px。
pub fn segment_icon_px(size: Size) -> f32 {
    match size {
        Size::XSmall => 14.,
        Size::Small => 16.,
        Size::Medium => 16.,
        Size::Large => 18.,
        Size::Size(height) => (height * 0.5).into(),
    }
}

/// 分段控件纯图标项的宽度：取段高的 1.25 倍，两格并排时天然等宽且图标居中。
pub fn segment_icon_width(size: Size) -> Pixels {
    segment_geometry(size).0 * 1.25
}

/// 分段格的圆角与内层填充的圆角：从轨道圆角开始，按轨道留白和描边宽度逐层向内收。
///
/// 返回值顺序是 (分段格外圆角, 内层填充圆角)，都按 0 兜底，主题圆角为 0 时不会出现负半径。
pub fn segment_radii(outer_radius: Pixels) -> (Pixels, Pixels) {
    let cell_radius = (outer_radius - px(SEGMENT_TRACK_INSET)).max(px(0.));
    let fill_radius = (cell_radius - px(RING_WIDTH)).max(px(0.));
    (cell_radius, fill_radius)
}

/// 双层边框输入框里那枚元素的高度：组件按尺寸给的输入高度再减去 1px。
///
/// 元素自己还要画 1px 的下内边框，所以它包住的内容正好比默认矮 2px；整枚控件的总高 =
/// 外层上下各 1px + 内层上边 1px + 元素 (尺寸高度 − 1px) = 尺寸高度 + 2px，与同尺寸的
/// 渐变描边按钮、渐变描边下拉菜单齐平。
pub fn double_border_input_height(size: Size) -> Pixels {
    match size {
        // input_h: XSmall h_5 (20) / Small h_6 (24) / Medium h_8 (32) / Large h_11 (44)
        Size::XSmall => px(19.),
        Size::Small => px(23.),
        Size::Medium => px(31.),
        Size::Large => px(43.),
        Size::Size(height) => height - px(1.),
    }
}
