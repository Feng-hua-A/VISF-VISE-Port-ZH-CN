# VISF-VISE-Port v1.2.0 简体中文完整汉化版

基于开源项目 [froudump/VISF-VISE-Port (v1.2.0)](https://git.gtahub.st/froudump/VISF-VISE-Port)（**GPL-3.0** 协议）二次编译的完整简体中文汉化版，适配 **GTA 6 Xbox Series v1.0.2.1（VODKA + VISE）**。

> 📌 **安装前提**：本汉化版直接复用 GTA 6 官方中文字库与 Windows 系统微软雅黑字体，请确保你的 GTA 6 游戏语言为**官方中文**。

---

## ✨ 汉化与优化内容

1. **Esc 暂停菜单全量汉化**：
   - `VISF 设置` 入口、标题、6 大分页（`常规 / 约会 / 兼职 / 手机 / 场景 / 按键`）、全部开关/选项名称与帮助说明、`开 / 关` 文本及实时动态按键提示；
   - **100% 兼容原版配置**：所有配置键名（`intimacy.*`）保持原样，原有 `mods.ini` 与 `intimacy-keys.ini` 无需重配。
2. **游戏内所有互动提示与对话汉化**：
   - 右下角原生提示：瞄准互动（`搭讪 / 温和搭讪 / 大胆邀约回家 / 亲密互动（全裸/留衣/比基尼/保留服装）/ 共度时光 / 送她回家（长按）`）、车内选座、家具/墙边提示、钢管舞/电臀舞/俱乐部上班/街头拉客提示、陌生人删除提示；
   - 全部 11 类互动弹窗、12 组搭讪多轮对话、约会短信通知、手机 Fappages 底栏与 Pester 预约提示、场景右下角完整操作面板与三项提示。
3. **中文字体与排版底层修复**：
   - GDI 精灵渲染（`sprite.rs`、`talk_ui.rs`、`sent_bubble.rs`、`scene_panel.rs`、`fappages_screen.rs`）统一启用 `DEFAULT_CHARSET` 并优先使用 **`Microsoft YaHei UI`（微软雅黑）**；
   - 新增 **CJK 中文按字自动换行与避头标点处理**（`talk_ui.rs`、`sent_bubble.rs`），修复无空格中文长句溢出屏幕或标点落行首的问题。

---

## 📥 安装方法（直接覆盖）

1. 先从上游下载安装原版 `VISF-VISE-Port v1.2.0`（保留原有动作包 `mods/intimacy/packs/` 等全部资源文件）；
2. 前往本仓库 **Releases** 下载 `VISF-VISE-Port-v1.2.0-ZH-CN.zip`；
3. 关闭游戏与 VODKA 启动器，将压缩包内的 `visf.dll` 覆盖到 `VODKA\mods\visf.dll`（建议先备份原版）；
4. 启动游戏即可生效。

---

## 🔨 从源码自行编译

在 `payload/` 目录下使用 Rust `1.101+`（Windows `x86_64-pc-windows-msvc` 或 `x86_64-pc-windows-gnullvm`）执行：

```bash
cd payload
cargo build --release --locked
```

编译产物 `bbc_mods.dll` 重命名为 `visf.dll` 即可使用（导出符号 `DllMain` / `bbc_mod_init`，无第三方运行时 DLL 依赖）。

---

## 📜 开源协议与鸣谢

- 本仓库完整遵循原项目 **GNU General Public License v3.0**（详见 [LICENSE](./LICENSE)）；
- 完整版权与原作者鸣谢见 [CREDITS.md](./CREDITS.md) 与上游仓库 [froudump/VISF-VISE-Port](https://git.gtahub.st/froudump/VISF-VISE-Port)。
