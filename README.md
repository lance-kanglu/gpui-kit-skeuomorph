# gpui-kit-skeuomorph

GPUI Kit 的拟物样式规格层：把渐变描边按钮、双层边框输入框、进度条与滑块的**色值推导、尺寸口径与几何常量**抽成可复用依赖，展示与逐像素验证留在 [gpui-kit-demo](https://github.com/lance-kanglu/gpui_kit_demo)。

> 当前版本：**v0.1** (版本号以 `Cargo.toml` 为准)

## 部署流程

### 依赖说明

| 程序 | 版本 | 说明 |
| --- | :-: | --- |
| Rust | ≥1.85 | 使用 `edition 2024` |
| gpui-kit | 0.7.3 | 唯一直接依赖，带出 gpui / gpui-base / gpui-component / assets |

具体依赖请查阅 `Cargo.toml`；本 crate 只依赖 `gpui-kit` 一个包，不必另外声明 `gpui-pre` 或 `gpui-component`。

### 具体步骤

```bash
# 1. 克隆到本地，与使用它的程序放在同一层目录
git clone https://github.com/lance-kanglu/gpui-kit-skeuomorph.git
cd gpui-kit-skeuomorph

# 2. 验证能独立编译
cargo check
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
| `double_border` | `DoubleBorderSpec` | 双层边框输入框的四道边框与文字色 |
| `progress` | `track_color` / `fill_color` / `disabled_fill` | 进度条与滑块的槽色、进度色与禁用档 |
| `color` | `to_hex` / `brightness` / `mix` / `foreground_on` | 色值换算与对比度选色 |
| `geometry` | `RING_WIDTH` / `FOCUS_HALO_INSET` / `segment_geometry` | 描边宽度、聚焦环偏移与尺寸口径 |

### 示例

```rust
use gpui_kit_skeuomorph::{GradientOutlineSpec, GradientPrimarySpec, to_hex};

// 中性款：浅色与深色各是一份固定色值，不随主题色变化。
let spec = GradientOutlineSpec::normal(false);
println!("#{:06x}", to_hex(spec.fill)); // #fbfbfb

// 主要款：由当前主题色现场推导，按下优先于悬停。
let spec = GradientPrimarySpec::from_primary(primary, dark);
let (ring_start, ring_end) = spec.ring_pair(pressed, hovered);
let foreground = spec.foreground_for(pressed);
```

> **注意：** 本 crate 只放规格，不画控件。按下、悬停、聚焦这些交互状态由消费方自己记，库不提供状态实体。

## 更新说明

### v0.1

第一个版本，收录自 `gpui-kit-demo` 的四套自创样式规格：渐变描边按钮 (中性 / 主要)、双层边框输入框、进度条与滑块，以及共用的色值换算与几何口径。
