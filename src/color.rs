//! 色值换算：所有自创样式的颜色都从这里推导出来。
//!
//! 口径统一在 sRGB 上做运算 (`Rgba` 的三个通道)，与网页 CSS 的 `filter` 与混色行为
//! 对齐；不做 HSL 亮度调整，因为那样会改掉色相、也改不动饱和度之外的观感。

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
