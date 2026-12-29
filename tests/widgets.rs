//! 组件层的行为测试：在无头窗口里真实派发点击，确认回调与选中状态都动。
//!
//! 这里只断言「事件真的走通了」，不核对像素 —— 外观由 demo 的逐页抓图负责。

use gpui_kit::base::Root;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    App, AppContext, Bounds, Context, ElementId, Entity, Render, Role, TestAppContext, Window,
    WindowBounds, WindowHandle, WindowOptions, div, prelude::*, px, rgb,
};
use gpui_kit_skeuomorph::{
    ChoiceCheckbox, ChoiceRadioGroup, DoubleBorderInput, GradientButton, GradientSegmented,
    SegmentItem, ThemeProgress, ThemeSlider,
};
use std::cell::Cell;
use std::rc::Rc;

fn open<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> (WindowHandle<Root>, Entity<V>) {
    cx.update(|cx| {
        let (window, content) = gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::maximized(None, cx))),
                ..Default::default()
            },
            cx,
            build,
        )
        .expect("open test window");
        (window.downcast::<Root>().expect("Base Root"), content)
    })
}

struct ButtonHarness {
    button: Entity<GradientButton>,
    clicks: Rc<Cell<usize>>,
}

impl Render for ButtonHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.button.clone())
    }
}

fn button_harness(
    cx: &mut TestAppContext,
    disabled: bool,
) -> (WindowHandle<Root>, Entity<ButtonHarness>) {
    cx.update(gpui_kit::init);
    let clicks = Rc::new(Cell::new(0));
    let counter = clicks.clone();
    open(cx, move |_window, cx| {
        let button = cx.new(|_| {
            let clicks = counter.clone();
            GradientButton::new()
                .label("点我")
                .disabled(disabled)
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
        });
        cx.new(|_| ButtonHarness {
            button,
            clicks: clicks.clone(),
        })
    })
}

#[gpui_kit::test]
fn gradient_button_fires_its_click_callback(cx: &mut TestAppContext) {
    let (handle, content) = button_harness(cx, false);
    let button_id = cx.update(|app| content.read(app).button.entity_id());
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(ElementId::View(button_id), cx);
    })
    .unwrap();
    assert_eq!(cx.update(|app| content.read(app).clicks.get()), 1);
}

#[gpui_kit::test]
fn disabled_gradient_button_ignores_clicks(cx: &mut TestAppContext) {
    let (handle, content) = button_harness(cx, true);
    let button_id = cx.update(|app| content.read(app).button.entity_id());
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(ElementId::View(button_id), cx);
    })
    .unwrap();
    assert_eq!(cx.update(|app| content.read(app).clicks.get()), 0);
}

#[gpui_kit::test]
fn gradient_segmented_tracks_the_clicked_segment(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| GradientSegmented::new(cx, ["甲", "乙", "丙"]).selected(0))
    });
    let segment_id = cx.update(|_app| {
        let view_element = ElementId::View(view.entity_id());
        // 与组件里的 `child_id` 同源：父 id 的 Display 拼上名字。
        ElementId::Name(format!("{view_element}-segment-2").into())
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let root = window.find(choice_id(&view, "root")).bounds();
        let ring = window.find(choice_id(&view, "segment-0-ring")).bounds();
        // 常态首段选中：覆盖层贴到整组外沿，盖住对应区域的轨道边线。
        assert_eq!(ring.origin.x, root.origin.x);
        assert_eq!(ring.origin.y, root.origin.y);
        assert_eq!(ring.size.height, root.size.height);
        window.click(segment_id, cx);
    })
    .unwrap();
    let selected = cx.update(|app| view.read(app).selected_index());
    assert_eq!(selected, 2);
}

#[gpui_kit::test]
fn gradient_segmented_ignores_clicks_when_disabled(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| {
            GradientSegmented::new(cx, ["甲", "乙", "丙"])
                .selected(0)
                .disabled(true)
        })
    });
    let segment_id = cx.update(|_app| {
        let view_element = ElementId::View(view.entity_id());
        // 与组件里的 `child_id` 同源：父 id 的 Display 拼上名字。
        ElementId::Name(format!("{view_element}-segment-2").into())
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let root = window.find(choice_id(&view, "root")).bounds();
        let ring = window.find(choice_id(&view, "segment-0-ring")).bounds();
        // 禁用态保持内嵌：选中块不盖住 1px 轨道边。
        assert_eq!(ring.origin.x, root.origin.x + px(1.));
        assert_eq!(ring.origin.y, root.origin.y + px(1.));
        assert_eq!(ring.size.height, root.size.height - px(2.));
        window.click(segment_id, cx);
    })
    .unwrap();
    let selected = cx.update(|app| view.read(app).selected_index());
    assert_eq!(selected, 0);
}

#[gpui_kit::test]
fn gradient_segmented_selected_item_ignores_left_clicks(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let selections = Rc::new(Cell::new(0));
    let counter = selections.clone();
    let (handle, view) = open(cx, move |_window, cx| {
        let counter = counter.clone();
        cx.new(move |cx| {
            let counter = counter.clone();
            GradientSegmented::new(cx, ["甲", "乙", "丙"])
                .selected(0)
                .on_select(move |_, _, _| counter.set(counter.get() + 1))
        })
    });
    let first = choice_id(&view, "segment-0");
    let second = choice_id(&view, "segment-1");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        // 选中项不响应左键：点它不改变选中，也不触发选中回调。
        window.click(first.clone(), cx);
        assert_eq!(view.read(cx).selected_index(), 0);
        assert_eq!(selections.get(), 0);

        // 未选中项照常点选并回报一次。
        window.click(second.clone(), cx);
        assert_eq!(view.read(cx).selected_index(), 1);
        assert_eq!(selections.get(), 1);

        // 新选中项自己不再响应。
        window.click(second, cx);
        assert_eq!(view.read(cx).selected_index(), 1);
        assert_eq!(selections.get(), 1);

        // 选区换走后，原选中项恢复可点选，随后再次变成选中项也不再响应。
        window.click(first.clone(), cx);
        assert_eq!(view.read(cx).selected_index(), 0);
        assert_eq!(selections.get(), 2);
        window.click(first, cx);
        assert_eq!(view.read(cx).selected_index(), 0);
        assert_eq!(selections.get(), 2);
    })
    .unwrap();
}

#[gpui_kit::test]
fn gradient_segmented_supports_keyboard_and_roles(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| GradientSegmented::new(cx, ["甲", "乙", "丙"]).selected(0))
    });
    let root = choice_id(&view, "root");
    let first = choice_id(&view, "segment-0");
    let second = choice_id(&view, "segment-1");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        // 整组是单选组，每一段是可切换的单选项。
        assert_eq!(window.find(root).role(), Some(Role::RadioGroup));
        assert_eq!(window.find(first.clone()).role(), Some(Role::RadioButton));

        // 右键把焦点交给整组，随后的方向键应当移动选中项。
        window.right_click(first, cx);
        window.press("right", cx);
        assert_eq!(view.read(cx).selected_index(), 1);
        window.render_frame(cx);
        assert_eq!(window.find(second).selected(), Some(true));

        window.press("end", cx);
        assert_eq!(view.read(cx).selected_index(), 2);
        window.press("home", cx);
        assert_eq!(view.read(cx).selected_index(), 0);
        // 第一段再往左应当绕到最后一段。
        window.press("left", cx);
        assert_eq!(view.read(cx).selected_index(), 2);
    })
    .unwrap();
}

#[gpui_kit::test]
fn gradient_segmented_supports_icon_items(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| {
            GradientSegmented::new(
                cx,
                [
                    SegmentItem::icon(gpui_kit::assets::IconName::Camera, "拍照"),
                    SegmentItem::icon(gpui_kit::assets::IconName::Video, "录像"),
                ],
            )
            .selected(0)
        })
    });
    let first = choice_id(&view, "segment-0");
    let second = choice_id(&view, "segment-1");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let root = window.find(choice_id(&view, "root"));
        let root_bounds = root.bounds();
        let ring = window.find(choice_id(&view, "segment-0-ring"));
        assert_eq!(ring.bounds().origin, root_bounds.origin);
        assert_eq!(ring.bounds().size.height, root_bounds.size.height);
        assert_eq!(ring.bounds().size.width, px(41.));
        assert_eq!(root.bounds().size.height, px(34.));
        let first = window.find(first);
        let second_boundary = window.find(second.clone());
        assert_eq!(first.label(), Some("拍照"));
        assert_eq!(second_boundary.label(), Some("录像"));
        assert_eq!(
            first.bounds().size.width,
            second_boundary.bounds().size.width
        );
        assert_eq!(first.bounds().size.width, px(40.));

        window.click(second, cx);
        assert_eq!(view.read(cx).selected_index(), 1);
        assert_eq!(
            view.read(cx).selected_label().map(|label| label.as_ref()),
            Some("录像")
        );
    })
    .unwrap();
}

fn choice_id(view: &Entity<impl Render>, name: &str) -> ElementId {
    let view_element = ElementId::View(view.entity_id());
    ElementId::Name(format!("{view_element}-{name}").into())
}

#[gpui_kit::test]
fn choice_checkbox_toggles_and_reports(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let toggles = Rc::new(Cell::new(0));
    let counter = toggles.clone();
    let (handle, view) = open(cx, move |_window, cx| {
        let counter = counter.clone();
        cx.new(move |cx| {
            let counter = counter.clone();
            ChoiceCheckbox::new(cx)
                .label("同意服务条款")
                .on_change(move |checked, _| {
                    if checked {
                        counter.set(counter.get() + 1);
                    }
                })
        })
    });

    let id = choice_id(&view, "control");
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    })
    .unwrap();

    assert!(cx.update(|app| view.read(app).is_checked()));
    assert_eq!(cx.update(|_| toggles.get()), 1);
}

#[gpui_kit::test]
fn disabled_choice_checkbox_ignores_clicks(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| ChoiceCheckbox::new(cx).label("同意").disabled(true))
    });

    let id = choice_id(&view, "control");
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    })
    .unwrap();

    assert!(!cx.update(|app| view.read(app).is_checked()));
}

#[gpui_kit::test]
fn choice_checkbox_can_be_disabled_at_runtime(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| ChoiceCheckbox::new(cx).label("同意").checked(true))
    });
    let id = choice_id(&view, "control");

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        view.update(cx, |view, cx| view.set_disabled(true, cx));
        window.render_frame(cx);
        window.click(id.clone(), cx);
        assert!(view.read(cx).is_checked(), "禁用后点击不该改变状态");

        view.update(cx, |view, cx| view.set_disabled(false, cx));
        window.render_frame(cx);
        window.click(id, cx);
        assert!(!view.read(cx).is_checked(), "解禁后点击应当切换");
    })
    .unwrap();
}

#[gpui_kit::test]
fn choice_radio_group_tracks_the_clicked_option(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| ChoiceRadioGroup::new(cx, ["小", "中", "大"]).selected(0))
    });

    let id = choice_id(&view, "option-2");
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    })
    .unwrap();

    assert_eq!(cx.update(|app| view.read(app).selected_index()), Some(2));
}

struct DoubleBorderHarness {
    input: Entity<DoubleBorderInput>,
    textarea: Entity<DoubleBorderInput>,
}

impl Render for DoubleBorderHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.input.clone())
            .child(self.textarea.clone())
    }
}

#[gpui_kit::test]
fn double_border_input_accepts_input_and_textarea(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, _) = open(cx, |window, cx| {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("路径"));
        let textarea = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 8));
        let input = cx.new(|cx| {
            DoubleBorderInput::new(input.clone(), window, cx)
                .map_input(|input| input.cleanable(true))
        });
        let textarea = cx.new(|cx| {
            DoubleBorderInput::new(textarea.clone(), window, cx)
                .readonly(true)
                .fill_height()
        });
        cx.new(|_| DoubleBorderHarness { input, textarea })
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
}

/// 单元格里那种「右键菜单交给宿主」的输入框：开关关掉后渲染不应出错。
struct CellMenuHarness {
    plain: Entity<DoubleBorderInput>,
    bare: Entity<DoubleBorderInput>,
}

impl Render for CellMenuHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.plain.clone())
            .child(self.bare.clone())
    }
}

#[gpui_kit::test]
fn double_border_input_renders_with_and_without_its_own_menu(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, _) = open(cx, |window, cx| {
        let plain = cx.new(|cx| InputState::new(window, cx).default_value("默认带菜单"));
        let bare = cx.new(|cx| InputState::new(window, cx).default_value("菜单交给宿主"));
        let plain = cx.new(|cx| DoubleBorderInput::new(plain.clone(), window, cx));
        // 关掉自带菜单后元素少一层 `ContextMenu` 包装，渲染与高度都不该变。
        let bare =
            cx.new(|cx| DoubleBorderInput::new(bare.clone(), window, cx).without_context_menu());
        cx.new(|_| CellMenuHarness { plain, bare })
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
}

struct ProgressSliderHarness {
    progress: Entity<ThemeProgress>,
    loading: Entity<ThemeProgress>,
    slider: Entity<ThemeSlider>,
    range: Entity<ThemeSlider>,
}

impl Render for ProgressSliderHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.progress.clone())
            .child(self.loading.clone())
            .child(self.slider.clone())
            .child(self.range.clone())
    }
}

#[gpui_kit::test]
fn theme_progress_and_slider_render(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, _) = open(cx, |_window, cx| {
        let single = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(40.));
        let range = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .default_value((25., 65.))
        });
        let progress = cx.new(|_| ThemeProgress::new().value(40.));
        let loading = cx.new(|_| ThemeProgress::new().loading(true));
        let slider = cx.new(|cx| ThemeSlider::new(single.clone(), cx));
        let range = cx.new(|cx| ThemeSlider::new(range.clone(), cx));
        cx.new(|_| ProgressSliderHarness {
            progress,
            loading,
            slider,
            range,
        })
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
}

struct ProgressWidthHarness {
    tiny: Entity<ThemeProgress>,
    normal: Entity<ThemeProgress>,
    empty: Entity<ThemeProgress>,
}

impl Render for ProgressWidthHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().w(px(200.)).child(self.tiny.clone()))
            .child(div().w(px(200.)).child(self.normal.clone()))
            .child(div().w(px(200.)).child(self.empty.clone()))
    }
}

/// 进度块的 id 由组件实体的 id 派生，与 `widgets::child_id` 的拼法一致。
fn progress_fill_id(view: &Entity<impl Render>) -> ElementId {
    ElementId::Name(format!("{}-fill", ElementId::View(view.entity_id())).into())
}

#[gpui_kit::test]
fn tiny_progress_floors_at_a_round_dot(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (tiny, normal, empty) = cx.update(|cx| {
        (
            cx.new(|_| ThemeProgress::new().value(1.)),
            cx.new(|_| ThemeProgress::new().value(40.)),
            cx.new(|_| ThemeProgress::new().value(0.)),
        )
    });
    let tiny_id = progress_fill_id(&tiny);
    let normal_id = progress_fill_id(&normal);
    let empty_id = progress_fill_id(&empty);

    let (handle, _) = open(cx, move |_window, cx| {
        cx.new(|_| ProgressWidthHarness {
            tiny,
            normal,
            empty,
        })
    });

    let (tiny, normal, empty) = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            (
                window.find(tiny_id).bounds(),
                window.find(normal_id).bounds(),
                window.find(empty_id).bounds(),
            )
        })
        .unwrap();

    assert_eq!(tiny.size.height, px(6.));
    assert_eq!(
        tiny.size.width,
        px(6.),
        "1% 在 200px 轨道上只有 2px 宽，应补成与条高等宽的圆点"
    );
    assert_eq!(normal.size.width, px(80.), "40% 不应被最小宽度改动");
    assert_eq!(empty.size.width, px(0.), "0% 仍然不画进度块");
}

struct TextColorHarness {
    field: Entity<DoubleBorderInput>,
}

impl Render for TextColorHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().gap_3().child(self.field.clone())
    }
}

/// 整框文字色可覆盖：构造时给一次、运行时再改回去，两条路径都要能渲染。
#[gpui_kit::test]
fn double_border_input_renders_with_a_text_color_override(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |window, cx| {
        let state = cx.new(|cx| TextareaState::new(window, cx).default_value("d41d8cd98f00b204"));
        let field = cx.new(|cx| {
            DoubleBorderInput::new(state.clone(), window, cx)
                .fill_height()
                .text_color(rgb(0x1a7f37).into())
        });
        cx.new(|_| TextColorHarness { field })
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        view.update(cx, |this, cx| {
            this.field
                .update(cx, |field, cx| field.set_text_color(None, cx));
        });
        window.render_frame(cx);
    })
    .unwrap();
}

/// 横排：三个选项必须落在同一行上，并且从左到右依次排开。
#[gpui_kit::test]
fn horizontal_radio_group_lays_options_in_one_row(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| {
            ChoiceRadioGroup::new(cx, ["MD5", "SHA-1", "SHA-256"])
                .horizontal()
                .item_gap(px(16.))
                .selected(0)
        })
    });

    let ids = ["option-0", "option-1", "option-2"].map(|name| choice_id(&view, name));
    let bounds = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            ids.map(|id| window.find(id).bounds())
        })
        .unwrap();

    for pair in bounds.windows(2) {
        assert_eq!(pair[0].origin.y, pair[1].origin.y, "横排的选项必须同高");
        assert!(
            pair[0].origin.x < pair[1].origin.x,
            "横排的选项要从左到右依次排开"
        );
    }
}

/// 选项文案可在运行时换掉：动态算法槽改名后选中项不变，改名的项还能被点中。
#[gpui_kit::test]
fn radio_group_options_can_be_renamed_at_runtime(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = open(cx, |_window, cx| {
        cx.new(|cx| {
            ChoiceRadioGroup::new(cx, ["MD5", "SHA-1", "SHA-256", "SHA-512", "SHA3-256"])
                .horizontal()
                .selected(4)
        })
    });

    cx.update(|app| {
        view.update(app, |this, cx| {
            this.set_options(["MD5", "SHA-1", "SHA-256", "SHA-512", "BLAKE2b-512"], cx);
        });
    });

    let last = choice_id(&view, "option-4");
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(last, cx);
    })
    .unwrap();

    let label = cx.update(|app| view.read(app).selected_label().cloned());
    assert_eq!(label, Some("BLAKE2b-512".into()));
}
