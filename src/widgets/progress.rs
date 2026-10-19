//! 主题色进度条与滑块组件：槽固定色，进度取主题色 `brightness(0.93)`，禁用档
//! 另换一套；滑块圆头复用渐变描边按钮的渐变描边。
//!
//! 两枚组件都只负责外观与悬停记账，进度 / 滑块的取值与交互仍由状态实体和
//! `gpui_base` 原语提供。

use crate::geometry::{FOCUS_HALO_WIDTH, RING_WIDTH};
use crate::gradient_outline::GradientOutlineSpec;
use crate::progress::{
    BAR_HEIGHT, SLIDER_HEIGHT, THUMB_SIZE, disabled_fill, fill_color, track_color,
};
use crate::widgets::child_id;
use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{
    Progress as BaseProgress, Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack,
};
use gpui_kit::component::{
    ActiveTheme as _,
    slider::{SliderEvent, SliderState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::time::Duration;

/// 主题色进度条：槽固定色，进度取主题色 `brightness(0.93)`。
///
/// ```ignore
/// let bar = cx.new(|_| ThemeProgress::new().value(40.));
/// let loading = cx.new(|_| ThemeProgress::new().loading(true));
/// div().child(bar).child(loading)
/// ```
///
/// 高度默认 [`BAR_HEIGHT`] (6px)，圆角取高度的一半；`value` 是 `0..100`，超出会钳住。
/// 非零但算出来窄于条高的进度按条高画成一个圆点：GPUI 会把四角半径钳到 `min(宽, 高) / 2`，
/// 不兜这一下的话左端会从半圆退化成竖直边。
/// 加载中模式忽略 `value`，画一段固定宽度的色带在槽里往返。
pub struct ThemeProgress {
    value: f32,
    height: Pixels,
    disabled: bool,
    loading: bool,
}

impl ThemeProgress {
    /// 新建一枚 0% 的进度条。
    pub fn new() -> Self {
        Self {
            value: 0.,
            height: px(BAR_HEIGHT),
            disabled: false,
            loading: false,
        }
    }

    /// 进度值，范围 `0..100`。
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0., 100.);
        self
    }

    /// 槽高，圆角自动取 `height / 2`。
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// 是否禁用：换成禁用槽色与禁用进度色。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 是否加载中：忽略 `value`，画不确定进度的往返色带。
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// 从外部改进度值，会触发重绘。
    pub fn set_value(&mut self, value: f32, cx: &mut Context<Self>) {
        let value = value.clamp(0., 100.);
        if self.value != value {
            self.value = value;
            cx.notify();
        }
    }

    /// 从外部切换高度，会触发重绘。
    pub fn set_height(&mut self, height: Pixels, cx: &mut Context<Self>) {
        if self.height != height {
            self.height = height;
            cx.notify();
        }
    }

    /// 从外部切换禁用态，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// 从外部切换加载中，会触发重绘。
    pub fn set_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        if self.loading != loading {
            self.loading = loading;
            cx.notify();
        }
    }
}

impl Default for ThemeProgress {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for ThemeProgress {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let track = track_color(dark, self.disabled);
        let fill = if self.disabled {
            disabled_fill(cx.theme().primary, track)
        } else {
            fill_color(cx.theme().primary)
        };
        let radius = self.height / 2.;
        let fraction = (self.value / 100.).clamp(0., 1.);
        let min_width = self.height;
        let view_id = ElementId::View(cx.entity_id());

        let bar = BaseProgress::new(child_id(&view_id, "bar"))
            .w_full()
            .relative()
            .h(self.height)
            .rounded(radius)
            .bg(track);

        if self.loading {
            // 动画参数与组件 `Progress::loading` 一致：左端在前半程推到 1，右端全程收到 0。
            bar.indeterminate(true).child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    // `left_0` 不能省：前半程只给 `right` 时左端按内容宽 (0) 计算，色带会隐身。
                    .left_0()
                    .bg(fill)
                    .rounded(radius)
                    .with_animation(
                        child_id(&view_id, "loading"),
                        Animation::new(Duration::from_secs(1)).repeat(),
                        move |this, delta| {
                            let start = relative(ease_in_out(((delta - 0.5) / 0.5).clamp(0., 1.)));
                            let end = relative(ease_in_out(1.0 - delta));
                            this.when(delta > 0.5, |this| this.left(start)).right(end)
                        },
                    ),
            )
        } else {
            bar.value(self.value).child(
                div()
                    .id(child_id(&view_id, "fill"))
                    .absolute()
                    .top_0()
                    .left_0()
                    .h_full()
                    .w(relative(fraction))
                    // 进度块窄于条高时半径会被钳到宽的一半，左端变成竖直边；非零进度
                    // 至少占满一个条高，两端才是完整半圆。
                    .when(fraction > 0., |this| this.min_w(min_width))
                    .bg(fill)
                    .rounded(radius)
                    // 让无头测试能按 id 找到进度块的真实边界；生产构建里是空操作。
                    .test_support(),
            )
        }
        .into_any_element()
    }
}

/// 主题色滑块：槽与进度取色同 [`ThemeProgress`]，圆头套渐变描边按钮同款渐变边框。
///
/// ```ignore
/// let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(40.));
/// let slider = cx.new(|cx| ThemeSlider::new(state.clone(), cx));
/// div().child(slider)
/// ```
///
/// 拖动、点击定位、键盘与无障碍仍由 [`SliderState`] 和 `gpui_base` 的滑块原语提供；
/// 组件只换配色、轨道高与圆头画法，并在悬停时给圆头补一圈 `theme.ring` @ 50%。
/// 同一个 `SliderState` 不要喂给两枚组件 —— 原地语的 a11y 节点 id 取自状态实体，
/// 复用会让 id 撞车。
pub struct ThemeSlider {
    state: Entity<SliderState>,
    disabled: bool,
    height: Pixels,
    hover_start: bool,
    hover_end: bool,
    _subscription: Subscription,
}

impl ThemeSlider {
    /// 绑定一个滑块状态；状态变化由组件自己订阅，宿主不用再 observe。
    pub fn new(state: Entity<SliderState>, cx: &mut Context<Self>) -> Self {
        let subscription = cx.subscribe(&state, |_, _, _: &SliderEvent, cx| {
            cx.notify();
        });
        Self {
            state,
            disabled: false,
            height: px(SLIDER_HEIGHT),
            hover_start: false,
            hover_end: false,
            _subscription: subscription,
        }
    }

    /// 槽高，默认 [`SLIDER_HEIGHT`] (6px)，圆角自动取 `height / 2`。
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// 是否禁用：换成禁用槽色与禁用进度色，圆头换压暗规格，也不接悬停。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 绑定的滑块状态。
    pub fn state(&self) -> &Entity<SliderState> {
        &self.state
    }

    /// 从外部切换高度，会触发重绘。
    pub fn set_height(&mut self, height: Pixels, cx: &mut Context<Self>) {
        if self.height != height {
            self.height = height;
            cx.notify();
        }
    }

    /// 从外部切换禁用态，会触发重绘。
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }
}

impl Render for ThemeSlider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        let track = track_color(dark, self.disabled);
        let fill = if self.disabled {
            disabled_fill(cx.theme().primary, track)
        } else {
            fill_color(cx.theme().primary)
        };
        let ring = if self.disabled {
            GradientOutlineSpec::disabled(dark)
        } else {
            GradientOutlineSpec::normal(dark)
        };
        let halo = cx.theme().ring.alpha(0.5);
        let height = self.height;
        let radius = height / 2.;
        let disabled = self.disabled;
        let hovered_start = self.hover_start;
        let hovered_end = self.hover_end;

        let (is_range, bar_start, bar_end, start_position, end_position) = {
            let state_ref = self.state.read(cx);
            let percentage = state_ref.percentage();
            (
                state_ref.value().is_range(),
                relative(percentage.start),
                relative(1. - percentage.end),
                relative(percentage.start),
                relative(percentage.end),
            )
        };

        let state = &self.state;
        let thumb = |position: DefiniteLength, start: bool, hovered: bool| -> AnyElement {
            SliderThumb::new(state)
                .axis(Axis::Horizontal)
                .start(start)
                .disabled(disabled)
                .absolute()
                // 圆头相对轨道条垂直居中，数值位置的水平中心落在圆头中心上。
                .top((height - px(THUMB_SIZE)) / 2.)
                .left(position)
                .ml(-px(THUMB_SIZE) / 2.)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .rounded_full()
                .size(px(THUMB_SIZE))
                .p(px(RING_WIDTH))
                .bg(linear_gradient(
                    // 0° 朝上，第一个色标落在下端，与渐变描边按钮同一画法。
                    0.,
                    linear_color_stop(ring.ring_bottom, 0.),
                    linear_color_stop(ring.ring_top, 1.),
                ))
                .when(!disabled, |this| {
                    this.on_hover(cx.listener(move |this, entered: &bool, _, cx| {
                        let hovered = if start {
                            &mut this.hover_start
                        } else {
                            &mut this.hover_end
                        };
                        if *hovered != *entered {
                            *hovered = *entered;
                            cx.notify();
                        }
                    }))
                })
                .when(!disabled && hovered, |this| {
                    this.child(
                        div()
                            .flex_none()
                            .absolute()
                            .top(-px(FOCUS_HALO_WIDTH))
                            .left(-px(FOCUS_HALO_WIDTH))
                            .right(-px(FOCUS_HALO_WIDTH))
                            .bottom(-px(FOCUS_HALO_WIDTH))
                            .rounded_full()
                            .border(px(FOCUS_HALO_WIDTH))
                            .border_color(halo),
                    )
                })
                .child(
                    div()
                        .flex_shrink_0()
                        .size_full()
                        .rounded_full()
                        .bg(ring.fill),
                )
                .into_any_element()
        };

        BaseSlider::new(state)
            .axis(Axis::Horizontal)
            .disabled(disabled)
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .w_full()
            .child(
                SliderTrack::new(state)
                    .axis(Axis::Horizontal)
                    .disabled(disabled)
                    .flex()
                    .items_center()
                    .h_6()
                    .w_full()
                    .flex_shrink_0()
                    .child(
                        SliderIndicator::new(state)
                            .relative()
                            .w_full()
                            .h(height)
                            .bg(track)
                            .rounded(radius)
                            .child(
                                div()
                                    .absolute()
                                    .h_full()
                                    .left(bar_start)
                                    .right(bar_end)
                                    .bg(fill)
                                    .rounded(radius),
                            )
                            .when(is_range, |this| {
                                this.child(thumb(start_position, true, hovered_start))
                            })
                            .child(thumb(end_position, false, hovered_end)),
                    ),
            )
            .into_any_element()
    }
}
