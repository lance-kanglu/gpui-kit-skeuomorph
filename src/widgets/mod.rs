//! 逐实例组件：每枚控件一个视图实体，宿主 `cx.new` 出来放进元素树即可。
//!
//! 与 `interaction` / `segmented` / `select` 里的「注册表 + 自由函数」相比，这一层把状态
//! 直接放在组件实体上：不需要 `key`、不需要宿主订阅、也不会因为同一页多枚控件而互相干扰。
//!
//! | 组件 | 说明 |
//! | --- | --- |
//! | [`GradientButton`] | 渐变描边按钮 (中性 / 主要) |
//! | [`GradientSegmented`] | 分段控件 |
//! | [`GradientSelect`] | 渐变描边下拉菜单 |
//! | [`DoubleBorderInput`] | 双层边框输入框 (单行 / 多行) |
//! | [`ThemeProgress`] / [`ThemeSlider`] | 主题色进度条与滑块 |
//! | [`ChoiceCheckbox`] / [`ChoiceSwitch`] / [`ChoiceRadioGroup`] | 选择控件 (自创勾选框 / 开关 / 单选组) |

pub mod button;
pub mod choice;
pub mod input;
pub mod progress;
pub mod segmented;
pub mod select;

pub use button::{GradientButton, GradientButtonKind};
pub use choice::{ChoiceCheckbox, ChoiceRadioGroup, ChoiceSwitch, nudged_text};
pub use input::{DoubleBorderField, DoubleBorderInput};
pub use progress::{ThemeProgress, ThemeSlider};
pub use segmented::GradientSegmented;
pub use select::GradientSelect;

use gpui_kit::*;

/// 由视图自己的 id 派生一个子元素的 id。
///
/// 组件以 [`ElementId::View`] 为根，子元素把实体 id 拼进普通 `Name` 里，这样同一页里的
/// 多枚同类控件永远不撞 id，也不要求宿主再起名字。
pub(crate) fn child_id(parent: &ElementId, name: impl Into<SharedString>) -> ElementId {
    let name = name.into();
    ElementId::Name(format!("{parent}-{name}").into())
}
