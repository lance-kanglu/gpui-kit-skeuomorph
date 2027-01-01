# gpui-kit-skeuomorph

GPUI Kit 的拟物样式层，分两层：**规格** (色值推导、尺寸口径与几何常量) 与**组件** (每枚控件一个视图实体、不需要 key)。`cargo run --example showcase` 可以直接看全部组件，展示不再依赖外部仓库。

> 当前版本：**v0.3.1** (版本号以 `Cargo.toml` 为准)

## 预览

`cargo run --example showcase` 的浅色与深色效果：

![浅色主题](docs/showcase-light.png)

![深色主题](docs/showcase-dark.png)

## 部署流程

### 依赖说明

| 程序 | 版本 | 说明 |
| --- | :-: | --- |
| Rust | ≥1.100 | 使用 `edition 2024`，官方 GPUI 0.3.0 的宏依赖 1.100 稳定的 `str::trim_prefix` |
| gpui-kit | 1.2.0 | 唯一直接依赖，带出 gpui / gpui-base / gpui-component / assets |

具体依赖请查阅 `Cargo.toml`；本 crate 只依赖 `gpui-kit` 一个包，不必另外声明 `gpui-pre` 或 `gpui-component`。

### 具体步骤

```bash
# 1. 克隆到本地，与使用它的程序放在同一层目录
git clone https://github.com/lance-kanglu/gpui-kit-skeuomorph.git
cd gpui-kit-skeuomorph

# 2. 验证能独立编译
cargo check

# 3. 运行组件展示 (加 SKEUOMORPH_THEME=dark 看深色)
cargo run --example showcase
```

## 使用说明

### 接入方式

在消费方的 `Cargo.toml` 里按 `rev` 锁定，避免仓库里的中间提交被意外带进去：

```toml
[dependencies]
gpui-kit-skeuomorph = { git = "https://github.com/lance-kanglu/gpui-kit-skeuomorph.git", rev = "<提交号>" }
```

改样式时要立刻看到效果，把那行临时换成 `path`：

```toml
gpui-kit-skeuomorph = { path = "../gpui-kit-skeuomorph" }
```

### 模块

| 模块 | 内容 | 一句话 |
| --- | --- | --- |
| `gradient_outline` | `GradientOutlineSpec` | 中性渐变描边按钮，浅色与深色各一套固定色值 |
| `gradient_primary` | `GradientPrimarySpec` | 主要款，全部由当前主题色按 brightness 推导 |
| `double_border` | `DoubleBorderSpec` | 双层边框输入框的四道边框、填充与文字色 |
| `choice` | `ChoiceSpec` / `TextNudge` | 勾选框、开关与单选组的色值、几何与文字光学补偿 |
| `progress` | `track_color` / `fill_color` / `disabled_fill` | 进度条与滑块的槽色、进度色与禁用档 |
| `segment_track` | `SegmentTrackSpec` / `UNSELECTED_FOREGROUND_ALPHA` / `UNSELECTED_FILL_ALPHA` / `UNSELECTED_BORDER_ALPHA` | 分段控件未选中区域的中性底色、1px 纯色边与未选中前景不透明度，底色与边线分明暗两套固定值，常态底色与边线同为 70% 不透明度 |
| `widgets` | `GradientButton` / `GradientSegmented` / `SegmentItem` / `GradientSelect` / `DoubleBorderInput` / `DoubleBorderField` / `ThemeProgress` / `ThemeSlider` / `ChoiceCheckbox` / `ChoiceSwitch` / `ChoiceRadioGroup` | 逐实例组件：状态在组件里，不需要 key；分段控件支持文字项与纯图标项，以及方向键与 Home / End；双层边框输入框收单行与多行，进度条与滑块绑定状态实体 |
| `color` | `to_hex` / `brightness` / `mix` / `foreground_on` / `tinted_surface` / `perceptual_lightness` | 色值换算、对比度选色，以及「混入主题色但明度不变」的表面底色 |
| `geometry` | `RING_WIDTH` / `FOCUS_HALO_INSET` / `SEGMENT_TRACK_INSET` / `segment_geometry` / `segment_radii` | 描边宽度、聚焦环偏移、分段轨道留白、同心圆角与尺寸口径 |

### 组件

组件层是唯一入口，每枚控件一个视图实体，状态在组件自己身上；宿主只需要 `cx.new` 把它建出来、放进元素树。元素 id 取实体 id，所以**不需要 key**。

```rust
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::slider::SliderState;
use gpui_kit_skeuomorph::{
    ChoiceCheckbox, ChoiceRadioGroup, ChoiceSwitch, DoubleBorderInput, GradientButton,
    GradientSegmented, GradientSelect, SegmentItem, ThemeProgress, ThemeSlider,
};

let save = cx.new(|_| {
    GradientButton::new()
        .primary()
        .label("保存")
        .on_click(|_, _, _| { /* ... */ })
});
let level = cx.new(|cx| GradientSegmented::new(cx, ["小", "中", "大"]).selected(1));
let media = cx.new(|cx| {
    GradientSegmented::new(cx, [
        SegmentItem::icon(gpui_kit::assets::IconName::Camera, "拍照"),
        SegmentItem::icon(gpui_kit::assets::IconName::Video, "录像"),
    ])
    .selected(0)
});
let language = cx.new(|_| {
    GradientSelect::new(px(220.), ["Rust", "Go", "TypeScript"]).placeholder("选择语言")
});

// 双层边框输入框：外观由规格决定，聚焦环由组件自己订阅输入框的 Focus / Blur
let path = cx.new(|cx| InputState::new(window, cx).placeholder("可执行文件路径"));
let path_field = cx.new(|cx| DoubleBorderInput::new(path.clone(), window, cx));

// 多行文本走同一个组件，只把状态换成 TextareaState (auto_grow 照旧)
// 需要撑满父容器时加 .fill_height()，只读时用 .readonly(true)
let bio = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 8));
let bio_field = cx.new(|cx| DoubleBorderInput::new(bio.clone(), window, cx));

// 进度条与滑块：配色由规格现场推导，滑块的状态与交互仍由 SliderState 提供
let progress = cx.new(|_| ThemeProgress::new().value(40.));
let volume = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(35.));
let volume_slider = cx.new(|cx| ThemeSlider::new(volume.clone(), cx));

// 选择控件：状态在组件里，左键只切换、不抢焦点 (聚焦用 Tab 或右键)
let notify = cx.new(|cx| ChoiceSwitch::new(cx).label("开启通知"));
let agree = cx.new(|cx| ChoiceCheckbox::new(cx).label("同意服务条款").checked(true));
let size = cx.new(|cx| ChoiceRadioGroup::new(cx, ["小", "中", "大"]).selected(1));

div()
    .child(save)
    .child(level)
    .child(media)
    .child(language)
    .child(path_field)
    .child(bio_field)
    .child(progress)
    .child(volume_slider)
    .child(notify)
    .child(agree)
    .child(size)
```

选中项需要从外部改时，调组件自己的方法：`segmented.update(cx, |seg, cx| seg.set_selected(2, cx))`；读回用 `selected_index()` / `selected_label()`。

分段控件的文字项直接传字符串；纯图标项用 `SegmentItem::icon(图标, 无障碍名称)` 构造，名称不显示，由 `selected_label()` 返回，图标项按段高等比定宽。使用内置 Lucide 图标时，宿主需要像展示页一样注册 `AllAssets`。外轮廓是带 1px 纯色边的中性圆角轨道，选中项画与默认渐变描边按钮同源的 1px 渐变描边，没有分隔线和阴影；常态选中块覆盖在轨道之上，选中区域的轨道边线被压在下面，不会与选中描边并排；未选中区域的底色按 `UNSELECTED_FILL_ALPHA` (0.7)、边线按 `UNSELECTED_BORDER_ALPHA` (0.7) 透出宿主背景，未选中项的图标与文字按 `UNSELECTED_FOREGROUND_ALPHA` (0.7) 降低不透明度，选中项保持全不透明，禁用态继续用禁用前景色且轨道不乘透明度；禁用时轨道不显边，选中项和按钮一样退化为纯色描边。只有未选中项响应左键：悬停不改底色，按下时做纯色反馈；选中项不显示手形光标、不进入按下态，也不会再次触发选中回调；右键仍可把焦点交给整组。

`DoubleBorderInput::new` 收 `Entity<InputState>` 或 `Entity<TextareaState>`，两者都通过 `Into` 落到 `DoubleBorderField`；单行按尺寸压高度，多行默认保留 `auto_grow`。只读用 `.readonly(true)`，仍可聚焦、选择与复制，右键菜单会禁用剪切与粘贴；多行需要撑满父容器时用 `.fill_height()`，外壳与输入区都改成 `h_full`，高度交给外层容器。文字色默认取规格的前景色，需要「整框按状态变色」时用 `.text_color(hsla)` 覆盖 (运行时可再调 `set_text_color`，禁用态仍按同一口径压暗)。单行还要挂 `cleanable` / `mask_toggle` / `prefix` / `suffix` 这类元素级选项时用 `.map_input(|input| ...)`，闭包每次渲染都会跑一次，多行忽略。右键菜单由组件接管：原生菜单被顶掉，换成 GPUI 自绘的剪切 / 复制 / 粘贴 / 全选；禁用时文字色先反解组件的 50% 压暗，最终 glyph 落在规格色上。宿主自己挂了右键菜单时 (表格单元格就是这种) 用 `.without_context_menu()` 关掉组件这份，改在自己的菜单里调 `context_menu_for`：外层菜单打开时会先抢走焦点，组件靠 `window.focused_input` 反查目标就落空了，`context_menu_for` 把动作落点直接钉在这枚输入框上，菜单项照旧按选区与 `readonly` 决定禁用态。

单选组默认纵向；一行放得下时用 `.horizontal()` 改成横排，`item_gap(px)` 调选项间距。选项文案需要跟着外部状态变时 (例如最后一项要当场改名) 用 `set_options(.., cx)`：焦点句柄按新长度补齐或截断，选中项越界时回到「未选中」，与新建时的口径一致。

`ThemeProgress` / `ThemeSlider` 把 `progress` 规格里的颜色与几何接到 `gpui_base` 原语上：进度条值 `0..100`、支持加载中；滑块绑定 `SliderState`，单值 / 区间 / 禁用与圆头悬停都由组件处理。同一个 `SliderState` 不要喂给两枚组件，原语的 a11y 节点 id 取自状态实体。进度块窄于条高时按条高画成一个圆点 (200px 轨道上 1% 就落在这里)，避免 GPUI 把四角半径钳到宽的一半后左端变成方角；0% 仍然什么都不画。

### 文字光学补偿

`items_center` 居中的是文字的**行盒**，不是墨迹；CJK 字形没有西文那样的降部，墨迹在行盒里天然偏下 —— 200% 缩放下实测 14px 标签低 1 个物理像素 (0.5 逻辑像素)、12px 行内小字低 2 个物理像素 (1 逻辑像素)。不补的话，勾选框 / 开关右边的标签看着会「矮半格」，同一行里的小字读数还要更明显。

选择控件默认按这两个实测值把行盒抬回来 (`TextNudge::default()`，`relative().top(-nudge)`)，只改绘制位置：行高、点击区域与聚焦环都不动。换掉主题字体后墨迹的相对位置会变，这时覆盖它 —— 宿主的行内小字要用同一个量，才能和标签落在同一条中线上：

```rust
use gpui_kit_skeuomorph::{ChoiceCheckbox, TextNudge, nudged_text};

let nudge = TextNudge { label: px(1.), small: px(1.5) };
let agree = cx.new(|cx| {
    ChoiceCheckbox::new(cx)
        .label("同意服务条款")
        .text_nudge(nudge)
});
let readout = nudged_text("当前：已勾选", nudge.small);
```

### 键盘操作

选择控件建在 `gpui_base` 的无样式原语上，键盘、焦点与无障碍语义由原语提供；分段控件自己补了同一套：

| 按键 | 作用 |
| --- | --- |
| Tab | 把焦点交给控件 (分段控件整组只占一个停靠点) |
| ← / ↑ | 选中分段控件的上一段 |
| → / ↓ | 选中分段控件的下一段 |
| Home / End | 跳到分段控件的第一段 / 最后一段 |
| Enter / Space | 切换 / 确认勾选框、开关与单选组 |
| 右键 | 把焦点交给分段控件或选择控件 (左键只切换、不抢焦点) |

### 画布底色

`tinted_surface` 把主题色按比例混进一块表面，再把明度钉回原值 —— 于是底色「带一点主题色的倾向」，却不比原来更亮或更暗。适合用户自绘的画布、侧栏这类大面积底色：

```rust
use gpui_kit_skeuomorph::{perceptual_lightness, tinted_surface};

// #f9f9f9 那一档的画布，混入 6% 主题色；明度仍是 #f9f9f9 的。
let canvas = tinted_surface(rgb(0xf9f9f9).into(), primary, 0.06);
let target = perceptual_lightness(rgb(0xf9f9f9).into());
assert!((perceptual_lightness(canvas) - target).abs() < 1e-3);
```

三条约定：

- **明度**按 OKLab 的 L 定，不用 HSL 明度也不用相对亮度：近白处 HSL 固定 L 时通道跨度上限只有 12/255，近黑处相对亮度差一格 8 bit 就是 10%；
- **色度**受 sRGB 色域限制：近白处蓝色系最多只装得下 OKLab 色度 0.009 左右，`k` 再大也压回同一个结果；近黑处余量大得多，同一个 `k` 看着却更弱，所以深浅两档的比例要分开定；
- **中性主题色** (系统没给强调色时) 混色不改色相，归一回原明度就是原色，不必写特例。

## 更新说明

### v0.3.1

- 分段控件未选中部分的 1px 边线乘上 `UNSELECTED_BORDER_ALPHA` (0.7)，与底色同为 70% 不透明度；边线色值 (浅色 `#e4e4e4`、深色 `#363636`) 与禁用态保持不变。

### v0.3

- 升级到 `gpui-kit 1.2.0` 与 `gpui-component 1.2.0`：默认后端从 `gpui-pre` 切换为官方 `gpui 0.3.0`，最低 Rust 版本提高到 1.100；
- 适配 `WindowBounds::centered` 新增的 `display_id` 参数与异步 `open_window`；无头测试改用同步窗口并显式挂载 `Base Root`；
- 展示页在 Windows 下用 `DWMWA_USE_IMMERSIVE_DARK_MODE` 同步原生标题栏深浅色，覆盖官方 GPUI 0.3.0 的 Windows 后端只跟随系统外观的行为；启动与点击「切换深浅色」都会生效；
- 浅色 / 深色展示图按 `v0.3.0` 重新抓取；组件布局与主色块不变，文字与渐变描边出现新渲染器的抗锯齿差异，“加载中”进度条仍是 1 秒循环动画；
- `cargo test` 通过 22 个规格测试、18 个无头交互测试与文档测试。

### v0.2.9

- 分段控件未选中部分的 1px 边线改为浅色 `#e4e4e4`、深色 `#363636`，并取消边线透明度 (100% 不透明)；底色 70% 不透明度与禁用态保持不变。

### v0.2.8

- 分段控件未选中部分的 1px 边线加深：浅色 `#e4e4e4` → `#cccccc`，深色 `#242424` → `#3c3c3c`；禁用态保持原样。
- 未选中部分的底色与边线分别乘上 `UNSELECTED_FILL_ALPHA` (0.7) 与 `UNSELECTED_BORDER_ALPHA` (0.6)，透出宿主背景；禁用态不乘透明度，样式不变。
- 规格测试同步断言新的边线色值、常态底色 0.7 与边线 0.6 的不透明度，以及禁用态 1.0 的不透明度。

### v0.2.7

- 分段控件收紧交互：未选中项悬停不再改变底色，只在按下时保留纯色反馈；
- 选中项不再响应左键按下，不显示手形光标，也不进入按下态或再次触发选中回调；右键仍可把焦点交给整组；
- 补一条无头测试覆盖「选中项左键不改变选中也不触发回调，未选中项照常点选」，18 条行为测试通过。

### v0.2.6

- 分段控件整体改为带 1px 纯色边的中性圆角轨道与选中项渐变描边：去掉整组渐变外环、分隔线和整格底色，不添加阴影；浅色轨道底色 `#e8e8e8`、边线 `#e4e4e4`，深色轨道底色 `#202020`、边线 `#242424`；常态选中块覆盖轨道边线，选中区域只保留自身的渐变描边；选中项与默认渐变描边按钮共用描边、填充和按下状态规格，禁用态轨道不显边、选中项保持原来的内嵌外观并退化为纯色描边；
- 分段项新增 `SegmentItem`，支持带无障碍名称的纯图标项，原有文字字符串写法继续兼容；图标项按段高等比定宽并居中；
- 新增 `SegmentTrackSpec`、`SEGMENT_TRACK_INSET` 与 `segment_radii`，展示页补充纯图标分段和禁用态，浅色与深色预览图按当前外观重新抓取。
- 未选中项的图标与文字按 `UNSELECTED_FOREGROUND_ALPHA` (0.7) 降低不透明度，弱于选中项但强于禁用态，浅色与深色使用同一透明度；

### v0.2.5

- `DoubleBorderInput` 新增 `.text_color(hsla)` / `set_text_color(..)`：覆盖规格里写死的文字色，供「整框按状态变色」的宿主用 (校验结果一致 / 部分一致 / 不一致分别落到 success / warning / danger)；底色、边框、聚焦环与禁用压暗口径不变；
- `ChoiceRadioGroup` 新增 `.horizontal()` 与 `.item_gap(px)`：选项可排成一行，给窄窗口里的「算法 / 单位」这类短选项用；
- `ChoiceRadioGroup` 新增 `set_options(.., cx)`：运行时换整组文案，焦点句柄按新长度补齐或截断，选中项越界时回到未选中；动态算法槽这类「最后一项要当场改名」的场景不必重建控件；
- 补三条无头测试：横排的选项同一行且从左到右、改名后仍能点中、输入框带文字色覆盖能渲染。

### v0.2.4

- `DoubleBorderInput` 新增 `.without_context_menu()`：关掉组件自带的自绘右键菜单，给外层已经挂了右键菜单的宿主用 (表格单元格)；
- 新增 `DoubleBorderInput::context_menu_for`：以这枚输入框为目标构造同一套剪切 / 复制 / 粘贴 / 全选。自带菜单靠 `window.focused_input` 反查目标，外层菜单先抢走焦点后就解析不到，菜单项点下去没有落点；这个方法把动作目标直接钉在实体上，外层菜单开着也照常可用；
- 补一条渲染测试覆盖「带菜单」与「菜单交给宿主」两种形态。

### v0.2.3

- 选择控件新增运行时 `set_disabled`：`ChoiceCheckbox` / `ChoiceSwitch` / `ChoiceRadioGroup` 都能在构造后切换禁用态并触发重绘，宿主不必再养一枚「禁用孪生」控件；
- 补一条无头点击测试：禁用后点击不切换状态，解禁后恢复。

### v0.2.2

- `DoubleBorderInput` 新增 `.readonly(bool)`：单行与多行都可只读，保留聚焦、选择与复制；右键菜单在只读时禁用剪切与粘贴；
- `DoubleBorderInput` 新增 `.fill_height()`：多行输入框的外壳与输入区改为 `h_full`，高度由外层容器决定，不再被 `auto_grow` 的行数固定；
- 补无头渲染测试覆盖只读 + 撑满高度的多行组合。

### v0.2.1

- **`GradientSelect` 补充配置 setter**：新增 `set_width` / `set_options` / `set_disabled`，预设切换与侧栏折叠时原地更新，不重建控件，也不丢焦点与展开状态；
- **展示页统一进度条高度**：72% 那条改用默认 6px，与 40% 一致，展示页不再演示自定义高度；
- **浅色输入框换底色**：填充由 `#ffffff` 改为 `#fdfdfd`，下内边框取填充色、跟着落到同色；深色与禁用档不变；
- 浅色 / 深色展示图按 v0.2.1 重新抓取。

### v0.2

- **移除函数式 API**：删除 `interaction` / `segmented` / `select` 三个模块，以及 `GradientButtonState` / `FocusState` / `HoverState` / `gradient_shell` / `track_focus` / `SegmentedState` / `GradientSelectState` / `gradient_segmented` / `gradient_select`，组件层成为唯一入口；
- **分段控件支持键盘与无障碍**：整组只占一个 Tab 停靠点，方向键 / Home / End 改变选中，补齐 `RadioGroup` / `RadioButton` 角色与 `aria_label` / `toggled` / `selected`；
- **新增 `examples/showcase.rs`**：一页展示全部组件，`SKEUOMORPH_THEME=dark` 可指定启动主题；
- 文档补充明暗两张展示图与键盘操作表。

### v0.1.6

- 新增 `tinted_surface`：把主题色按比例混进一块表面、再把明度钉回原值，用于画布 / 侧栏这类带一点主题色倾向的大面积底色；
- 新增 `perceptual_lightness`：OKLab 的感知明度，核对两块表面「是不是一样亮」时用它；
- 补规格测试：多种主题色在浅色与深色两档底色上的明度偏差、近白处色域饱和、中性主题色原样还原，以及浅色 / 深色两档的取值。

### v0.1.5

- 修复 `ThemeProgress` 小进度时的左端圆角：进度块窄于条高时 GPUI 会把四角半径钳到 `min(宽, 高) / 2`，左端从半圆退化成竖直边，还会盖到槽的圆弧外面；现在非零进度按条高兜一个最小宽度 (画成圆点)，0% 仍然不画；
- 补无头渲染测试：200px 轨道上 1% / 40% / 0% 三档的进度块宽度与高度。

### v0.1.4

- 新增 `ThemeProgress` 组件：槽色 / 进度色 / 禁用档走 `progress` 规格，值 `0..100`，支持自定义高度与加载中动画；
- 新增 `ThemeSlider` 组件：绑定 `SliderState`，单值 / 区间 / 禁用、跟踪槽与圆头悬停环都在组件里，圆头复用渐变描边按钮的渐变规格；
- 补无头渲染测试：进度条 (常态 / 加载中) 与滑块 (单值 / 区间) 同页渲染。

### v0.1.3

- `DoubleBorderInput` 新增 `map_input`：给单行元素挂 `cleanable` / `mask_toggle` / `prefix` / `suffix` 这类元素级选项，闭包每次渲染跑一次；多行忽略；
- 单行与多行、右键菜单、禁用文字反解的测试继续覆盖。

### v0.1.2

- 新增 `DoubleBorderInput` 组件：绑定 `Entity<InputState>` 或 `Entity<TextareaState>` (统一落到 `DoubleBorderField`)，自己订阅输入框的 Focus / Blur 维护聚焦环，单行按尺寸压高度、多行保留 `auto_grow`；
- 组件接管右键菜单：原生菜单换成 GPUI 自绘的剪切 / 复制 / 粘贴 / 全选，动作目标钉回聚焦的输入框；
- 禁用文字色用 `undim_text` 反解组件的 50% 压暗，最终 glyph 落在规格色上；
- 新增无头测试：同一个组件同时渲染单行与多行。

### v0.1.1

- 新增 `choice` 规格模块：选择控件 (Checkbox / Switch / RadioGroup) 的色值、几何与 `TextNudge` 光学补偿；色值覆盖常态 / 激活 / 聚焦 / 禁用四态，Switch 滑块复用渐变描边按钮的渐变规格；
- 新增三枚组件 `ChoiceCheckbox` / `ChoiceSwitch` / `ChoiceRadioGroup`：建在 `gpui_base` 的无样式原语上 (选中、键盘、焦点与无障碍由原语提供)，
  左键只切换不抢焦点，禁用后完全不接事件；每枚控件可用 `.text_nudge(..)` 覆盖文字补偿量；
- 新增 `nudged_text`：宿主渲染行内小字时用同一个补偿量，与标签落在同一条光学中线上。

### v0.1

第一个版本，收录自 `gpui-kit-demo` 的两层内容：

- 四套自创样式规格：渐变描边按钮 (中性 / 主要)、双层边框输入框、进度条与滑块；
- 交互状态实体与三件控件件：渐变描边外壳、分段控件、渐变描边下拉菜单；
- 组件层：`GradientButton` / `GradientSegmented` / `GradientSelect` 三个逐实例组件，元素 id 取实体 id，不需要 key；
- 共用的色值换算与几何口径；
- 6 个状态机单测、12 个规格测试与 4 个无头交互测试 (真实派发点击)。
