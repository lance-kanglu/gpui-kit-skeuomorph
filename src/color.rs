//! 色值换算：所有自创样式的颜色都从这里推导出来。
//!
//! 口径统一在 sRGB 上做运算 (`Rgba` 的三个通道)，与网页 CSS 的 `filter` 与混色行为
//! 对齐；不做 HSL 亮度调整，因为那样会改掉色相、也改不动饱和度之外的观感。
//!
//! 唯一的例外是 [`tinted_surface`]：它要把混出来的颜色钉回某个**感知明度**，而 HSL
//! 明度与相对亮度在近白 / 近黑处都与观感脱节 (近白处 HSL 固定 L 时通道跨度上限只有
//! 12/255；近黑处相对亮度差一格 8 bit 就是 10%)，所以那里临时换算到 OKLab 的 L，
//! 其余通道口径不变。

use gpui_kit::*;

/// 把颜色转回 6 位 hex (0xRRGGBB)，供规格表回显；按 sRGB 通道四舍五入。
pub fn to_hex(color: Hsla) -> u32 {
    let rgba = Rgba::from(color);
    ((rgba.r * 255.).round() as u32) << 16
        | ((rgba.g * 255.).round() as u32) << 8
        | (rgba.b * 255.).round() as u32
}

/// 网页 CSS `filter: brightness(k)` 的等价实现：sRGB 三个通道同乘 k，越界钳到 1.0。
///
/// 主要款渐变描边按钮的描边与填充、双层边框输入框的聚焦色，以及进度条的进度色
/// 都用它从主题色推导。
pub fn brightness(color: Hsla, k: f32) -> Hsla {
    let rgba = Rgba::from(color);
    Rgba {
        r: (rgba.r * k).min(1.),
        g: (rgba.g * k).min(1.),
        b: (rgba.b * k).min(1.),
        a: rgba.a,
    }
    .into()
}

/// 按 `k` 的比例把 `from` 往 `to` 混：sRGB 三通道线性插值，alpha 一起混。
///
/// `k = 0` 得 `from`，`k = 1` 得 `to`。禁用档的进度色用它往槽色混合。
pub fn mix(from: Hsla, to: Hsla, k: f32) -> Hsla {
    let (base, target) = (Rgba::from(from), Rgba::from(to));
    let inv = 1. - k;
    Rgba {
        r: base.r * inv + target.r * k,
        g: base.g * inv + target.g * k,
        b: base.b * inv + target.b * k,
        a: base.a * inv + target.a * k,
    }
    .into()
}

/// 色块的 WCAG 相对亮度 (0.0 ~ 1.0)，用来在近黑与白之间挑对比度更高的那个。
pub fn relative_luminance(color: Rgba) -> f32 {
    fn channel(value: f32) -> f32 {
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }

    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

/// 摆在 `fill` 上的前景色：相对亮度低于 0.2 用白色，否则用近黑 `#1a1a1a`。
///
/// 黄色、橙色这类浅强调色配白字看不清，所以按对比度二选一，而不是固定取主题前景。
pub fn foreground_on(fill: Hsla) -> Hsla {
    if relative_luminance(Rgba::from(fill)) < 0.2 {
        rgb(0xffffff).into()
    } else {
        rgb(0x1a1a1a).into()
    }
}

/// 反解禁用态的文字源色。
///
/// 组件在禁用时会再把文字色压 50% 不透明度，glyph 最终落在 `0.5 * 源色 + 0.5 * 填充`；
/// 想让它正好等于规格色，源色就得取 `2 * 规格色 - 填充` (逐通道，越界钳到 `[0, 1]`)。
/// 浅色下 `#a1a1a1` 反解成 `#474747`、深色下 `#595959` 反解成 `#999999`，两者被压半后
/// 都正好回到规格值。
pub fn undim_text(target: Hsla, fill: Hsla) -> Hsla {
    let (target, fill) = (Rgba::from(target), Rgba::from(fill));
    Rgba {
        r: (2. * target.r - fill.r).clamp(0., 1.),
        g: (2. * target.g - fill.g).clamp(0., 1.),
        b: (2. * target.b - fill.b).clamp(0., 1.),
        a: 1.,
    }
    .into()
}

/// 颜色的感知明度 (OKLab 的 L：0 是纯黑、1 是纯白)。
///
/// 近白与近黑处都比 HSL 明度与相对亮度更贴近观感，用来核对「两块表面的明度是不是
/// 一样」—— 画布底色与卡片底色的层次，靠的就是这一档读数。
pub fn perceptual_lightness(color: Hsla) -> f32 {
    oklab(Rgba::from(color)).0
}

/// 混入一点主题色、但明度钉在 `base` 上的一块表面底色。
///
/// `k = 0` 得 `base`，`k` 越大混入越多。两步：先按 `k` 把 `accent` 混进 `base`
/// ([`mix`]，sRGB 通道)，再把混出来的颜色拉回 `base` 的感知明度
/// ([`perceptual_lightness`]) —— 只改明度，色相与色度都留着；色度超出 sRGB 色域时
/// 按比例往下压，明度仍然钉在 `base` 上。
///
/// 三个边界行为值得记着：
/// - 主题色是中性灰 (色度为 0) 时混色不改色相，归一回原明度后就是 `base` 本身，所以
///   「系统没给强调色」不必写特例；
/// - 近白处的色域余量很小：`#f9f9f9` 那一档蓝色系最多只装得下 OKLab 色度 0.009 左右，
///   `k` 再大也只会压回同一个结果 (见规格测试 `tinted_surface_saturates_near_white`)；
/// - alpha 取 `base` 的：它是「一块表面」，不是叠上去的一层。
pub fn tinted_surface(base: Hsla, accent: Hsla, k: f32) -> Hsla {
    let base_rgba = Rgba::from(base);
    let lightness = oklab(base_rgba).0;

    let mixed = Rgba::from(mix(base, accent, k));
    let (_, a, b) = oklab(mixed);
    let chroma = (a * a + b * b).sqrt();
    let (sin, cos) = b.atan2(a).sin_cos();

    // 把色度压到当前明度的色域内：近白处余量只有百分之几，不压会钳出偏色。
    let (mut inside, mut outside) = (0., chroma);
    for _ in 0..24 {
        let mid = (inside + outside) * 0.5;
        if in_gamut(oklab_to_linear(lightness, mid * cos, mid * sin)) {
            inside = mid;
        } else {
            outside = mid;
        }
    }
    let (r, g, b) = oklab_to_linear(lightness, inside * cos, inside * sin);
    Rgba {
        r: from_linear(r),
        g: from_linear(g),
        b: from_linear(b),
        a: base_rgba.a,
    }
    .into()
}

/// sRGB 编码的通道值转线性光。
fn to_linear(channel: f32) -> f32 {
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

/// 线性光转回 sRGB 编码的通道值，顺带钳进 `[0, 1]`。
fn from_linear(channel: f32) -> f32 {
    let channel = channel.clamp(0., 1.);
    if channel <= 0.003_130_8 {
        channel * 12.92
    } else {
        1.055 * channel.powf(1. / 2.4) - 0.055
    }
}

/// OKLab 正变换 (Ottosson 的原始矩阵)，输入 `Rgba` 的 sRGB 编码通道。
fn oklab(color: Rgba) -> (f32, f32, f32) {
    let (r, g, b) = (to_linear(color.r), to_linear(color.g), to_linear(color.b));
    let l = 0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_99 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

/// OKLab 逆变换，输出线性光的 sRGB 通道 (可能超出 `[0, 1]`)。
fn oklab_to_linear(lightness: f32, a: f32, b: f32) -> (f32, f32, f32) {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_35 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    (
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    )
}

/// 线性光的 sRGB 通道是否落在色域内 (留一点余量，免得 8 bit 量化后钳出偏色)。
fn in_gamut(rgb: (f32, f32, f32)) -> bool {
    const EPS: f32 = 1. / 4096.;
    let (r, g, b) = rgb;
    r >= -EPS && r <= 1. + EPS && g >= -EPS && g <= 1. + EPS && b >= -EPS && b <= 1. + EPS
}
