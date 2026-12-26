<p align="center">
  <img src="docs/images/logo-round.png" alt="VISF 简体中文汉化版" width="320">
</p>

> ⚠️ **仅限成年人（18+）**：本模组包含成人向互动内容。

# VISF-VISE-Port v1.2.0 简体中文汉化版

**GTA 6（Xbox Series v1.0.2.1 / VODKA + VISE）** 的 **VISF 亲密互动框架**完整简体中文汉化版，基于开源上游 [froudump/VISF-VISE-Port v1.2.0](https://git.gtahub.st/froudump/VISF-VISE-Port)（GPL-3.0）重新编译。

- 📥 **直接下载汉化版 isf.dll**：👉 [**前往 Releases 下载最新版本**](https://github.com/Feng-hua-A/VISF-VISE-Port-ZH-CN/releases/latest)
- 📦 **更多 GTA 6 模组汉化**（911 / 成人生涯 / 汽车旅馆 / 车行 / ModMee 等）：👉 [**GTA6-Mods-ZH-CN 汉化合集**](https://github.com/Feng-hua-A/GTA6-Mods-ZH-CN)

---

## ✨ 汉化与修复内容

- **Esc 暂停菜单全量汉化**：VISF 设置 入口、标题、6 大分页（常规 / 约会 / 兼职 / 手机 / 场景 / 按键）、全部开关与帮助说明、开 / 关 及动态按键提示（100% 兼容原有 mods.ini 与 intimacy-keys.ini）。
- **游戏内界面全覆盖**：右下角瞄准互动提示、车内选座、家具/墙边提示、11 类互动弹窗、12 组搭讪多轮对话、俱乐部/钢管舞/电臀舞/街头拉客、约会短信通知、手机 Fappages/Pester 提示、场景操作面板。
- **中文字体与换行修复**：所有 GDI 绘制面板切换为微软雅黑（Microsoft YaHei UI + DEFAULT_CHARSET），补齐中文按字自动换行与避头标点，解决中文溢出屏幕问题。

---

## 🛠️ 安装方法

1. 确保 GTA 6 游戏本体已切换为**官方中文**，且已正常安装原版 VISF-VISE-Port v1.2.0（保留 mods/intimacy/packs/ 等动作包）；
2. 前往 [**Releases**](https://github.com/Feng-hua-A/VISF-VISE-Port-ZH-CN/releases/latest) 下载 VISF-VISE-Port-v1.2.0-ZH-CN.zip；
3. 关闭游戏与 VODKA，将压缩包内的 mods/visf.dll 覆盖到 VODKA\mods\visf.dll（建议先备份原版）；
4. 启动游戏即可生效。

---

## 🔨 源码编译与开源协议

`ash
cd payload
cargo build --release --locked
`

- 遵循上游 **GNU General Public License v3.0** 协议（详见 [LICENSE](./LICENSE)），原作者鸣谢见 [CREDITS.md](./CREDITS.md)；
- 原版英文说明已归档至 [README_EN.md](./README_EN.md)。