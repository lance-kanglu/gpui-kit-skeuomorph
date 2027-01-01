//! 规格层的回归测试：这些数字属于样式规格本身，改动必须是有意的。
//!
//! 只断言公开 API 算出来的取值，不依赖任何渲染链路 —— 规格层一旦漂移，这里先红。

use gpui_kit::component::Size;
use gpui_kit::{Hsla, px, rgb};
use gpui_kit_skeuomorph::*;

#[test]
fn neutral_gradient_outline_matches_spec() {
    let light = GradientOutlineSpec::normal(false);
    assert_eq!(to_hex(light.ring_bottom), 0xcccccc);
    assert_eq!(to_hex(light.ring_top), 0xe5e5e5);
    assert_eq!(to_hex(light.fill), 0xfbfbfb);
    assert_eq!(to_hex(light.foreground), 0x333333);
    assert_eq!(to_hex(light.hover), 0xf0f0f0);
    assert_eq!(to_hex(light.active), 0xe8e8e8);
    assert_eq!(to_hex(light.pressed_foreground), 0x5d5d5d);

    let dark = GradientOutlineSpec::normal(true);
    assert_eq!(to_hex(dark.ring_bottom), 0x303030);
    assert_eq!(to_hex(dark.ring_top), 0x353535);
    assert_eq!(to_hex(dark.fill), 0x2d2d2d);
    assert_eq!(to_hex(dark.foreground), 0xfafafa);
}

#[test]
fn pressed_ring_swaps_the_endpoints() {
    let spec = GradientOutlineSpec::normal(false);
    assert_eq!(
        spec.ring_pair(true),
        (spec.pressed_ring_bottom, spec.ring_bottom)
    );
    assert_eq!(spec.ring_pair(false), (spec.ring_bottom, spec.ring_top));
    assert_eq!(spec.foreground_for(true), spec.pressed_foreground);
    assert_eq!(spec.foreground_for(false), spec.foreground);
}

#[test]
fn disabled_specs_drop_the_gradient_and_the_theme_color() {
    let disabled = GradientOutlineSpec::disabled(false);
    assert_eq!(to_hex(disabled.ring_bottom), to_hex(disabled.ring_top));
    assert_eq!(to_hex(disabled.fill), to_hex(disabled.hover));

    let primary_disabled = GradientPrimarySpec::disabled(true);
    assert_eq!(
        to_hex(primary_disabled.fill),
        to_hex(GradientOutlineSpec::disabled(true).fill)
    );
    assert_eq!(
        to_hex(primary_disabled.foreground),
        to_hex(GradientOutlineSpec::disabled(true).foreground)
    );
}

#[test]
fn primary_spec_derives_from_the_theme_color() {
    let primary: Hsla = rgb(0x0078d4).into();
    let spec = GradientPrimarySpec::from_primary(primary, false);

    assert_eq!(to_hex(spec.fill), to_hex(brightness(primary, 0.90)));
    // 上下端必须不同，否则画出来不是渐变。
    assert_ne!(to_hex(spec.ring_bottom), to_hex(spec.ring_top));
    // 悬停描边比常态更亮、按下描边比常态更暗。
    assert!(to_hex(spec.hover_ring_top) > to_hex(spec.ring_top));
    assert!(to_hex(spec.pressed_ring_top) < to_hex(spec.ring_top));
    // 按下优先于悬停。
    assert_eq!(
        spec.ring_pair(true, true),
        (spec.pressed_ring_bottom, spec.pressed_ring_top)
    );
}

#[test]
fn progress_colors_follow_the_spec() {
    assert_eq!(to_hex(track_color(false, false)), 0xcccccc);
    assert_eq!(to_hex(track_color(false, true)), 0xe5e5e5);
    assert_eq!(to_hex(track_color(true, false)), 0x303030);
    assert_eq!(to_hex(track_color(true, true)), 0x151515);

    let primary: Hsla = rgb(0x0078d4).into();
    assert_eq!(
        to_hex(fill_color(primary)),
        to_hex(brightness(primary, FILL_BRIGHTNESS))
    );
    let track = track_color(false, true);
    assert_eq!(
        to_hex(disabled_fill(primary, track)),
        to_hex(mix(fill_color(primary), track, DISABLED_MIX))
    );
}

#[test]
fn double_border_height_keeps_rows_aligned() {
    for (size, expected) in [
        (Size::XSmall, 19.),
        (Size::Small, 23.),
        (Size::Medium, 31.),
        (Size::Large, 43.),
    ] {
        assert_eq!(double_border_input_height(size), px(expected));
    }
}

#[test]
fn double_border_spec_colors_are_fixed() {
    let light = DoubleBorderSpec::normal(false);
    assert_eq!(to_hex(light.outer), 0xbbbbbb);
    assert_eq!(to_hex(light.focus_outer), 0xa3a3a3);
    assert_eq!(to_hex(light.inner), 0xededed);
    assert_eq!(to_hex(light.fill), 0xfdfdfd);
    assert_eq!(to_hex(light.inner_bottom), 0xfdfdfd);
    assert_eq!(to_hex(light.foreground), 0x333333);
    // 填充是实色：不取主题 `input_background()`，深色那个令牌带 30% 透明度。
    assert_eq!(light.fill.a, 1.);

    let dark = DoubleBorderSpec::normal(true);
    assert_eq!(to_hex(dark.outer), 0x5d5d5d);
    assert_eq!(to_hex(dark.focus_outer), 0x737373);
    assert_eq!(to_hex(dark.inner), 0x252525);
    assert_eq!(to_hex(dark.fill), 0x151515);
    assert_eq!(to_hex(dark.inner_bottom), 0x151515);
    assert_eq!(to_hex(dark.foreground), 0xfafafa);
    assert_eq!(dark.fill.a, 1.);
}

#[test]
fn double_border_inner_bottom_follows_the_fill() {
    let disabled_light = DoubleBorderSpec::disabled(false);
    assert_eq!(to_hex(disabled_light.outer), 0xebebeb);
    assert_eq!(to_hex(disabled_light.inner), 0xfbfbfb);
    assert_eq!(to_hex(disabled_light.fill), 0xfbfbfb);
    assert_eq!(to_hex(disabled_light.foreground), 0xa1a1a1);

    let disabled_dark = DoubleBorderSpec::disabled(true);
    assert_eq!(to_hex(disabled_dark.outer), 0x232323);
    assert_eq!(to_hex(disabled_dark.inner), 0x191919);
    assert_eq!(to_hex(disabled_dark.fill), 0x191919);
    assert_eq!(to_hex(disabled_dark.foreground), 0x595959);

    for spec in [
        DoubleBorderSpec::normal(false),
        DoubleBorderSpec::normal(true),
        disabled_light,
        disabled_dark,
    ] {
        // 内层下边永远跟着填充走，两者不会各自漂移。
        assert_eq!(spec.inner_bottom, spec.fill);
    }
    // 禁用态不能聚焦，外框两色取同一个值。
    for spec in [disabled_light, disabled_dark] {
        assert_eq!(spec.outer_for(true), spec.outer_for(false));
    }
}

#[test]
fn segment_geometry_matches_the_button_sizes() {
    assert_eq!(segment_geometry(Size::XSmall), (px(20.), px(4.)));
    assert_eq!(segment_geometry(Size::Small), (px(24.), px(8.)));
    assert_eq!(segment_geometry(Size::Medium), (px(32.), px(10.)));
    // Large 的段高与 Medium 相同，只差内边距与字号。
    assert_eq!(segment_geometry(Size::Large), (px(32.), px(12.)));
    assert_eq!(segment_font_px(Size::XSmall), 12.);
    assert_eq!(segment_font_px(Size::Medium), 14.);
    assert_eq!(segment_font_px(Size::Large), 16.);

    assert_eq!(segment_icon_width(Size::XSmall), px(25.));
    assert_eq!(segment_icon_width(Size::Small), px(30.));
    assert_eq!(segment_icon_width(Size::Medium), px(40.));
    assert_eq!(segment_icon_width(Size::Large), px(40.));
    assert_eq!(segment_icon_px(Size::XSmall), 14.);
    assert_eq!(segment_icon_px(Size::Medium), 16.);
    assert_eq!(segment_icon_px(Size::Large), 18.);

    // 轨道上下留白与旧外环等宽，换结构后组件总高不变。
    for size in [Size::XSmall, Size::Small, Size::Medium, Size::Large] {
        let (height, _) = segment_geometry(size);
        assert_eq!(
            height + px(SEGMENT_TRACK_INSET * 2.),
            height + px(RING_WIDTH * 2.)
        );
    }
    assert_eq!(segment_radii(px(6.)), (px(5.), px(4.)));
    assert_eq!(segment_radii(px(1.)), (px(0.), px(0.)));
    assert_eq!(segment_radii(px(0.)), (px(0.), px(0.)));
}

#[test]
fn segment_track_colors_match_the_spec() {
    assert_eq!(UNSELECTED_FOREGROUND_ALPHA, 0.7);
    assert_eq!(UNSELECTED_FILL_ALPHA, 0.7);
    assert_eq!(UNSELECTED_BORDER_ALPHA, 0.6);
    assert_eq!(to_hex(SegmentTrackSpec::normal(false).fill), 0xe8e8e8);
    assert_eq!(to_hex(SegmentTrackSpec::normal(false).border), 0xcccccc);
    assert_eq!(to_hex(SegmentTrackSpec::normal(true).fill), 0x202020);
    assert_eq!(to_hex(SegmentTrackSpec::normal(true).border), 0x3c3c3c);
    // 常态底色 70% 不透明度，边线 60% 不透明度。
    for spec in [
        SegmentTrackSpec::normal(false),
        SegmentTrackSpec::normal(true),
    ] {
        assert_eq!(spec.fill.a, 0.7);
        assert_eq!(spec.border.a, 0.6);
    }
    assert_eq!(to_hex(SegmentTrackSpec::disabled(false).fill), 0xebebeb);
    assert_eq!(to_hex(SegmentTrackSpec::disabled(true).fill), 0x151515);
    // 禁用态不乘透明度，边线与底色同色，保持原来不显边的外观。
    assert_eq!(
        SegmentTrackSpec::disabled(false).border,
        SegmentTrackSpec::disabled(false).fill
    );
    assert_eq!(
        SegmentTrackSpec::disabled(true).border,
        SegmentTrackSpec::disabled(true).fill
    );
    assert_eq!(SegmentTrackSpec::disabled(false).fill.a, 1.);
    assert_eq!(SegmentTrackSpec::disabled(true).fill.a, 1.);
}

#[test]
fn foreground_picks_the_readable_side() {
    let white: Hsla = rgb(0xffffff).into();
    let near_black: Hsla = rgb(0x1a1a1a).into();
    assert_eq!(foreground_on(rgb(0x000000).into()), white);
    assert_eq!(foreground_on(rgb(0xffffff).into()), near_black);
}

#[test]
fn brightness_clamps_out_of_range_channels() {
    assert_eq!(to_hex(brightness(rgb(0xffffff).into(), 2.0)), 0xffffff);
    assert_eq!(to_hex(brightness(rgb(0x808080).into(), 0.0)), 0x000000);
}

#[test]
fn mix_endpoints_are_the_inputs() {
    let from: Hsla = rgb(0x102030).into();
    let to: Hsla = rgb(0xa0b0c0).into();
    assert_eq!(to_hex(mix(from, to, 0.0)), to_hex(from));
    assert_eq!(to_hex(mix(from, to, 1.0)), to_hex(to));
}

#[test]
fn undim_text_lands_on_the_spec_color_after_dim() {
    let fill: Hsla = rgb(0xfbfbfb).into();
    let target: Hsla = rgb(0xa1a1a1).into();
    let source = undim_text(target, fill);
    // 组件把源色压半后落在 0.5 * 源色 + 0.5 * 填充，正好等于规格色。
    assert_eq!(to_hex(mix(source, fill, 0.5)), to_hex(target));
}

#[test]
fn choice_spec_covers_the_light_and_dark_states() {
    let primary: Hsla = rgb(0x0078d4).into();
    let light = ChoiceSpec::new(false, primary, rgb(0xa3a3a3).into());
    assert_eq!(to_hex(light.fill), 0xffffff);
    assert_eq!(to_hex(light.border), 0xcccccc);
    assert_eq!(to_hex(light.active), 0x0070c5);
    assert_eq!(to_hex(light.symbol), 0xffffff);
    assert_eq!(to_hex(light.disabled_fill), 0xe5e5e5);
    assert_eq!(to_hex(light.disabled_border), 0xcccccc);
    assert_eq!(to_hex(light.disabled_foreground), 0xa1a1a1);
    assert_eq!(to_hex(light.disabled_active), 0x8eb8d9);
    assert_eq!(to_hex(light.disabled_symbol), 0xe6e6e6);

    let dark = ChoiceSpec::new(true, primary, rgb(0x737373).into());
    assert_eq!(to_hex(dark.fill), 0x151515);
    assert_eq!(to_hex(dark.border), 0x5d5d5d);
    assert_eq!(to_hex(dark.disabled_fill), 0x191919);
    assert_eq!(to_hex(dark.disabled_border), 0x353535);
    assert_eq!(to_hex(dark.disabled_foreground), 0x595959);
    assert_eq!(to_hex(dark.disabled_active), 0x0f3a5a);
    assert_eq!(to_hex(dark.disabled_symbol), 0xe6e6e6);

    // 聚焦环取主题 ring 的 50% 透明度。
    assert_eq!(light.ring.a, 0.5);
}

#[test]
fn choice_state_picks_the_matching_pair() {
    let spec = ChoiceSpec::new(false, rgb(0x0078d4).into(), rgb(0xa3a3a3).into());
    assert_eq!(spec.current(false, false), (spec.fill, spec.border));
    assert_eq!(spec.current(true, false), (spec.active, spec.active));
    assert_eq!(
        spec.current(false, true),
        (spec.disabled_fill, spec.disabled_border)
    );
    assert_eq!(
        spec.current(true, true),
        (spec.disabled_active, spec.disabled_active)
    );
    assert_eq!(spec.symbol_for(false), spec.symbol);
    assert_eq!(spec.symbol_for(true), spec.disabled_symbol);
}

#[test]
fn choice_thumb_switches_between_gradient_and_flat() {
    let primary: Hsla = rgb(0x0078d4).into();
    let light = ChoiceSpec::new(false, primary, rgb(0xa3a3a3).into());
    let dark = ChoiceSpec::new(true, primary, rgb(0x737373).into());

    // 常态：渐变描边按钮 (默认) 的两端色与填充。
    let light_thumb = light.thumb(false, false, false);
    assert_eq!(to_hex(light_thumb.ring_bottom), 0xcccccc);
    assert_eq!(to_hex(light_thumb.ring_top), 0xe5e5e5);
    assert_eq!(to_hex(light_thumb.fill), 0xfbfbfb);

    let dark_thumb = dark.thumb(true, true, false);
    assert_eq!(to_hex(dark_thumb.ring_bottom), 0x303030);
    assert_eq!(to_hex(dark_thumb.ring_top), 0x353535);
    assert_eq!(to_hex(dark_thumb.fill), 0x2d2d2d);

    // 禁用：两端同色、不再渐变；深色未激活抬到 #353535，已激活仍是 #232323。
    let light_off = light.thumb(false, false, true);
    assert_eq!(to_hex(light_off.ring_bottom), 0xebebeb);
    assert_eq!(to_hex(light_off.ring_top), 0xebebeb);
    assert_eq!(to_hex(light_off.fill), 0xfbfbfb);

    let dark_off = dark.thumb(true, false, true);
    assert_eq!(to_hex(dark_off.ring_bottom), 0x353535);
    assert_eq!(to_hex(dark_off.ring_top), 0x353535);
    assert_eq!(to_hex(dark_off.fill), 0x191919);

    let dark_on = dark.thumb(true, true, true);
    assert_eq!(to_hex(dark_on.ring_bottom), 0x232323);
    assert_eq!(to_hex(dark_on.ring_top), 0x232323);
    assert_eq!(to_hex(dark_on.fill), 0x191919);
}

#[test]
fn text_nudge_defaults_to_the_measured_offsets() {
    // 200% 缩放下实测：14px 标签差 1 物理像素、12px 小字差 2 物理像素。
    let nudge = TextNudge::default();
    assert_eq!(nudge.label, px(0.5));
    assert_eq!(nudge.small, px(1.));
}

/// 画布混色的代表主题色：暖、冷、紫、绿各一，外加中性灰。
const TINT_ACCENTS: [u32; 5] = [0xff8c00, 0x0078d4, 0x8764b8, 0x107c10, 0x171717];

#[test]
fn tinted_surface_keeps_the_base_lightness() {
    // 明度是这块表面的唯一硬指标：#f9f9f9 (浅色画布) 与 #0a0a0a (深色画布) 两档都要钉住。
    for base in [0xf9f9f9, 0xf5f5f5, 0x0a0a0a, 0x232323] {
        let base: Hsla = rgb(base).into();
        let target = perceptual_lightness(base);
        for &accent in &TINT_ACCENTS {
            for k in [0.03, 0.06, 0.10] {
                let tinted = tinted_surface(base, rgb(accent).into(), k);
                let lightness = perceptual_lightness(tinted);
                assert!(
                    (lightness - target).abs() < 5e-4,
                    "#{base:?} 混入 #{accent:06x} (k = {k}) 后明度 {lightness} 偏离目标 {target}"
                );
            }
        }
    }
}

#[test]
fn tinted_surface_matches_spec() {
    let light: Hsla = rgb(0xf9f9f9).into();
    assert_eq!(
        to_hex(tinted_surface(light, rgb(0x0078d4).into(), 0.06)),
        0xf4faff
    );
    assert_eq!(
        to_hex(tinted_surface(light, rgb(0xff8c00).into(), 0.06)),
        0xfff8f0
    );
    assert_eq!(
        to_hex(tinted_surface(light, rgb(0x107c10).into(), 0.06)),
        0xf5fbf5
    );

    let dark: Hsla = rgb(0x0a0a0a).into();
    assert_eq!(
        to_hex(tinted_surface(dark, rgb(0x0078d4).into(), 0.10)),
        0x020b14
    );
    assert_eq!(
        to_hex(tinted_surface(dark, rgb(0xff8c00).into(), 0.10)),
        0x120800
    );

    // k = 0 就是原色。
    assert_eq!(
        to_hex(tinted_surface(light, rgb(0x0078d4).into(), 0.)),
        0xf9f9f9
    );
}

#[test]
fn neutral_accent_leaves_the_surface_alone() {
    // 系统没给强调色时主题色是中性灰，混色不改色相，明度归位后应当原样还原。
    for base in [0xf9f9f9, 0x0a0a0a, 0x232323] {
        for k in [0.06, 0.40] {
            assert_eq!(
                to_hex(tinted_surface(rgb(base).into(), rgb(0x171717).into(), k)),
                base
            );
        }
    }
}

#[test]
fn tinted_surface_saturates_near_white() {
    // 近白处色域余量很小：蓝色系混到一定程度就顶到边界，k 再大也还是同一个颜色。
    let light: Hsla = rgb(0xf9f9f9).into();
    let blue: Hsla = rgb(0x0078d4).into();
    assert_eq!(
        to_hex(tinted_surface(light, blue, 0.06)),
        to_hex(tinted_surface(light, blue, 0.30))
    );
    // 但确实混进去了 (不再是中性灰)。
    assert_ne!(to_hex(tinted_surface(light, blue, 0.06)), 0xf9f9f9);
}
