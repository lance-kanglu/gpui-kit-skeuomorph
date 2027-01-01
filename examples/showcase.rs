//! 组件展示：把样式层的全部控件摆在一页里，启动时按环境变量选浅色或深色。
//!
//! ```bash
//! cargo run --example showcase
//! SKEUOMORPH_THEME=dark cargo run --example showcase
//! ```

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::*;
use gpui_kit_skeuomorph::{
    ChoiceCheckbox, ChoiceRadioGroup, ChoiceSwitch, DoubleBorderInput, GradientButton,
    GradientSegmented, GradientSelect, SegmentItem, ThemeProgress, ThemeSlider, tinted_surface,
};
#[cfg(target_os = "windows")]
use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
#[cfg(target_os = "windows")]
use std::mem::size_of_val;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::HWND;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};

/// 展示页固定用 Windows 蓝，避免 `Theme::change` 把 primary 重置成默认黑。
const ACCENT: u32 = 0x0078d4;

/// 切模式并钉回展示用的主题色。`Theme::change` 会重载注册表里的主题，
/// 顺带把 primary 重置成默认值，所以每次换模式都要重新写一遍。
fn set_theme(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    let dark = mode.is_dark();
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.colors.primary = rgb(ACCENT).into();
    });
    if let Some(window) = window {
        sync_native_titlebar(dark, window);
    }
}

/// 同步原生标题栏的深浅色。
///
/// 官方 GPUI 0.3.0 的 Windows 后端只按系统外观绘制标题栏，`App::set_window_appearance`
/// 在该平台也是空操作；应用自己换主题后直接写 DWM 属性。
#[cfg(target_os = "windows")]
fn sync_native_titlebar(dark: bool, window: &mut Window) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let enabled: i32 = i32::from(dark);
    unsafe {
        DwmSetWindowAttribute(
            handle.hwnd.get() as HWND,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &enabled as *const _ as *const _,
            size_of_val(&enabled) as u32,
        );
    }
}

#[cfg(not(target_os = "windows"))]
fn sync_native_titlebar(_dark: bool, _window: &mut Window) {}

/// 一张卡片要用的固定颜色与圆角，复制出来免得 `cx.theme()` 的借用跨过渲染。
#[derive(Clone, Copy)]
struct CardStyle {
    background: Hsla,
    border: Hsla,
    foreground: Hsla,
    muted: Hsla,
    radius: Pixels,
}

/// 组件展示页。
struct Showcase {
    save: Entity<GradientButton>,
    cancel: Entity<GradientButton>,
    disabled: Entity<GradientButton>,
    theme_toggle: Entity<GradientButton>,
    size: Entity<GradientSegmented>,
    density: Entity<GradientSegmented>,
    media: Entity<GradientSegmented>,
    media_disabled: Entity<GradientSegmented>,
    language: Entity<GradientSelect>,
    path: Entity<DoubleBorderInput>,
    bio: Entity<DoubleBorderInput>,
    progress: Entity<ThemeProgress>,
    progress_72: Entity<ThemeProgress>,
    loading: Entity<ThemeProgress>,
    slider: Entity<ThemeSlider>,
    range: Entity<ThemeSlider>,
    agreement: Entity<ChoiceCheckbox>,
    notify: Entity<ChoiceSwitch>,
    priority: Entity<ChoiceRadioGroup>,
}

impl Showcase {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let save = cx.new(|_| {
            GradientButton::new()
                .primary()
                .label("保存")
                .on_click(|_, _, _| {})
        });
        let cancel = cx.new(|_| GradientButton::new().label("取消"));
        let disabled = cx.new(|_| GradientButton::new().label("禁用").disabled(true));
        let theme_toggle = cx.new(|_| {
            GradientButton::new()
                .label("切换深浅色")
                .on_click(|_, window, cx| {
                    let next = if cx.theme().mode.is_dark() {
                        ThemeMode::Light
                    } else {
                        ThemeMode::Dark
                    };
                    set_theme(next, Some(window), cx);
                })
        });

        let size = cx.new(|cx| GradientSegmented::new(cx, ["小", "中", "大"]).selected(1));
        let density = cx.new(|cx| GradientSegmented::new(cx, ["紧凑", "标准", "宽松"]).selected(0));
        let media = cx.new(|cx| {
            GradientSegmented::new(
                cx,
                [
                    SegmentItem::icon(gpui_kit::assets::IconName::Camera, "拍照"),
                    SegmentItem::icon(gpui_kit::assets::IconName::Video, "录像"),
                ],
            )
            .selected(0)
        });
        let media_disabled = cx.new(|cx| {
            GradientSegmented::new(
                cx,
                [
                    SegmentItem::icon(gpui_kit::assets::IconName::Camera, "拍照"),
                    SegmentItem::icon(gpui_kit::assets::IconName::Video, "录像"),
                ],
            )
            .selected(1)
            .disabled(true)
        });
        let language =
            cx.new(|_| GradientSelect::new(px(220.), ["Rust", "Go", "TypeScript"]).selected(1));

        let path = cx.new(|cx| InputState::new(window, cx).placeholder("可执行文件路径"));
        let path = cx.new(|cx| {
            DoubleBorderInput::new(path.clone(), window, cx)
                .map_input(|input| input.cleanable(true))
        });
        let bio = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 4)
                .placeholder("备注")
        });
        let bio = cx.new(|cx| DoubleBorderInput::new(bio.clone(), window, cx));

        let progress = cx.new(|_| ThemeProgress::new().value(40.));
        let progress_72 = cx.new(|_| ThemeProgress::new().value(72.));
        let loading = cx.new(|_| ThemeProgress::new().loading(true));
        let slider = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(35.));
        let slider = cx.new(|cx| ThemeSlider::new(slider.clone(), cx));
        let range = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .default_value((25., 65.))
        });
        let range = cx.new(|cx| ThemeSlider::new(range.clone(), cx));

        let agreement = cx.new(|cx| ChoiceCheckbox::new(cx).label("同意服务条款").checked(true));
        let notify = cx.new(|cx| ChoiceSwitch::new(cx).label("开启通知").checked(true));
        let priority = cx.new(|cx| ChoiceRadioGroup::new(cx, ["低", "中", "高"]).selected(1));

        Self {
            save,
            cancel,
            disabled,
            theme_toggle,
            size,
            density,
            media,
            media_disabled,
            language,
            path,
            bio,
            progress,
            progress_72,
            loading,
            slider,
            range,
            agreement,
            notify,
            priority,
        }
    }
}

/// 一张带标题的卡片。
fn card(title: &'static str, hint: &'static str, style: CardStyle, body: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(style.radius)
        .bg(style.background)
        .border_1()
        .border_color(style.border)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(style.foreground)
                        .child(title),
                )
                .child(div().text_xs().text_color(style.muted).child(hint)),
        )
        .child(body)
        .into_any_element()
}

impl Render for Showcase {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (background, foreground, muted, border, primary, radius_lg) = {
            let theme = cx.theme();
            (
                theme.background,
                theme.foreground,
                theme.muted_foreground,
                theme.border,
                theme.primary,
                theme.radius_lg,
            )
        };
        let style = CardStyle {
            background: tinted_surface(background, primary, 0.02),
            border,
            foreground,
            muted,
            radius: radius_lg,
        };

        let header = div()
            .flex()
            .flex_row()
            .items_end()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child("gpui-kit-skeuomorph"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child("GPUI Kit 的拟物样式层 · 规格 + 逐实例组件"),
                    ),
            )
            .child(self.theme_toggle.clone());

        let buttons = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .child(self.save.clone())
            .child(self.cancel.clone())
            .child(self.disabled.clone());

        let segments = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(self.size.clone())
                    .child(self.density.clone())
                    .child(self.media.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(self.language.clone())
                    .child(self.media_disabled.clone()),
            );

        let inputs = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.path.clone())
            .child(self.bio.clone());

        let meters = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.progress.clone())
            .child(self.progress_72.clone())
            .child(self.loading.clone())
            .child(self.slider.clone())
            .child(self.range.clone());

        let choices = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.agreement.clone())
            .child(self.notify.clone())
            .child(self.priority.clone());

        let left = div()
            .flex()
            .flex_col()
            .gap_5()
            .w(px(520.))
            .child(card(
                "按钮",
                "中性 / 主要 / 禁用，1px 渐变描边",
                style,
                buttons.into_any_element(),
            ))
            .child(card(
                "分段与下拉",
                "中性轨道与渐变选中块，方向键与 Home / End 切换",
                style,
                segments.into_any_element(),
            ))
            .child(card(
                "输入",
                "双层边框，单行与多行共用一套外壳",
                style,
                inputs.into_any_element(),
            ));

        let right = div()
            .flex()
            .flex_col()
            .gap_5()
            .w(px(520.))
            .child(card(
                "进度与滑块",
                "进度条 40% / 72% / 加载中，滑块单值与区间",
                style,
                meters.into_any_element(),
            ))
            .child(card(
                "选择控件",
                "文字按 0.5px 光学补偿上抬，左键只切换不抢焦点",
                style,
                choices.into_any_element(),
            ));

        div()
            .size_full()
            .bg(background)
            .text_color(foreground)
            .flex()
            .justify_center()
            .p_8()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .w(px(1064.))
                    .child(header)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap_6()
                            .child(left)
                            .child(right),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .text_xs()
                            .text_color(muted)
                            .child("左键只切换、不抢焦点；右键或 Tab 聚焦，方向键切换分段")
                            .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::component::set_locale("zh-CN");

            let dark = match std::env::var("SKEUOMORPH_THEME").as_deref() {
                Ok("dark") => true,
                _ => false,
            };
            let mode = if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            set_theme(mode, None, cx);

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::centered(
                        None,
                        size(px(1120.), px(760.)),
                        cx,
                    )),
                    titlebar: Some(TitlebarOptions {
                        title: Some(
                            format!("gpui-kit-skeuomorph v{}", env!("CARGO_PKG_VERSION")).into(),
                        ),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let view = cx.new(|cx| Showcase::new(window, cx));
                    sync_native_titlebar(dark, window);
                    view
                },
            )
            .detach_and_log_err(cx);
        });
}
