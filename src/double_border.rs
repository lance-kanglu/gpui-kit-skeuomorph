//! 双层边框输入框：外层四边 1px + 内层上下各 1px (下边取填充色)。
//!
//! 四道边框各 1px，连同填充与文字都是固定色值，浅色与深色各一套；常态与禁用各一套。
//! 聚焦不改这些颜色，只在外面多一圈默认聚焦环。

use gpui_kit::*;

/// 双层边框的规格：四道边框各 1px (外层四边、内层上下各一边)。
#[derive(Clone, Copy)]
pub struct DoubleBorderSpec {
    /// 外层边框：常态浅 `#bbbbbb` / 深 `#5d5d5d`，禁用浅 `#ebebeb` / 深 `#232323`。
    pub outer: Hsla,
    /// 聚焦时的外层边框：浅 `#a3a3a3` / 深 `#737373` (与主题 `ring` 令牌同值)。
    pub focus_outer: Hsla,
    /// 内层上边：常态浅 `#ededed` / 深 `#252525`，禁用浅 `#fbfbfb` / 深 `#191919`。
    pub inner: Hsla,
    /// 内层下边：与填充同色，见 [`DoubleBorderSpec::normal`] 的分层说明。
    pub inner_bottom: Hsla,
    /// 填充：常态浅 `#fdfdfd` / 深 `#151515`，禁用浅 `#fbfbfb` / 深 `#191919`。
    pub fill: Hsla,
    /// 文字色：常态浅 `#333333` / 深 `#fafafa`，禁用浅 `#a1a1a1` / 深 `#595959`。
    pub foreground: Hsla,
}

impl DoubleBorderSpec {
    /// 常态：四道边框、填充与文字都是固定规格色。
    ///
    /// 填充固定为浅 `#fdfdfd` / 深 `#151515`，不取主题的 `input_background()` —— 那个令牌
    /// 在浅色下就是 `background`、深色下是「输入框边框色 @ 30% 不透明度」，会跟着主题跑
    /// (挂着 Mica 时 `background` 被改成全透明，填充跟着一起变透明)。这里是拟物规格，
    /// 填充与四道边框、文字同一个口径：写死，不随主题与系统材质变化。
    ///
    /// 下内边框直接取填充色 —— 这样内层那道 1px 在浅色下就是 `#fdfdfd`、深色下
    /// `#151515`，看起来是「填充色往上收了一道边」，不会多出一条深色横线。
    pub fn normal(dark: bool) -> Self {
        let (outer, focus_outer, inner, fill, foreground): (u32, u32, u32, u32, u32) = if dark {
            (0x5d5d5d, 0x737373, 0x252525, 0x151515, 0xfafafa)
        } else {
            (0xbbbbbb, 0xa3a3a3, 0xededed, 0xfdfdfd, 0x333333)
        };
        Self {
            outer: rgb(outer).into(),
            focus_outer: rgb(focus_outer).into(),
            inner: rgb(inner).into(),
            inner_bottom: rgb(fill).into(),
            fill: rgb(fill).into(),
            foreground: rgb(foreground).into(),
        }
    }

    /// 禁用：整套压暗，内层上边与填充同色，看上去只剩外框那圈。
    ///
    /// 取值与中性渐变描边按钮的禁用规格同一套 (浅 `#ebebeb` / `#fbfbfb` / `#a1a1a1`，
    /// 深 `#232323` / `#191919` / `#595959`)。
    pub fn disabled(dark: bool) -> Self {
        let (outer, inner, foreground): (u32, u32, u32) = if dark {
            (0x232323, 0x191919, 0x595959)
        } else {
            (0xebebeb, 0xfbfbfb, 0xa1a1a1)
        };
        Self {
            outer: rgb(outer).into(),
            // 禁用态不能聚焦，这个值取不到，跟着常态外框即可。
            focus_outer: rgb(outer).into(),
            inner: rgb(inner).into(),
            inner_bottom: rgb(inner).into(),
            fill: rgb(inner).into(),
            foreground: rgb(foreground).into(),
        }
    }

    /// 某一状态下的外框颜色：聚焦时换成 `focus_outer`。
    pub fn outer_for(&self, focused: bool) -> Hsla {
        if focused {
            self.focus_outer
        } else {
            self.outer
        }
    }
}
