<p align="center">
  <img src="assets/icon.png" width="112" alt="Lenovo Toolkit 图标">
</p>

<h1 align="center">Lenovo Toolkit</h1>

<p align="center"><b>一款面向联想笔记本的 Windows 小工具。</b></p>

<p align="center">
  电源模式、风扇、电池、灯光和 Fn 键，都在一个常驻托盘的轻量窗口里。<br>
  免费开源，用 Rust 编写。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/lenovo-toolkit/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/lenovo-toolkit?label=%E6%9C%80%E6%96%B0%E7%89%88" alt="最新版" valign="middle"></a></p>

> 这是非官方项目，与联想公司无关。应用会修改笔记本固件中的设置，使用风险由你自行承担。请只从本仓库的 [Releases](https://github.com/erikpuw/lenovo-toolkit/releases) 下载。

## 功能

| 功能 | 说明 |
|---|---|
| 电源模式 | 在安静、均衡、性能、极致和自定义之间切换，可用模式取决于机型。Fn+Q 照常可用。性能、极致和自定义需要接通电源。 |
| 自定义模式 | 自己设置功率限制。数值有风险时应用会提醒，也可以随时恢复 Lenovo 默认值。 |
| 风扇和传感器 | 查看温度、风扇转速，以及 CPU、GPU 和内存占用。 |
| 电池 | 可以快速充电，也可以充到 80% 就停，保护电池。还有夜间充电、USB 持续供电和最近 60 分钟的图表。 |
| 显卡和显示 | 切换显卡工作模式和刷新率，不需要独立显卡时可以停用。按 Fn+R 快速切换刷新率。 |
| 按键和灯光 | 调节键盘、徽标和接口灯光，锁定触控板、Fn 键或 Windows 键。Fn+F4 关闭麦克风，Fn+F9 打开应用。 |
| 通知 | 切换电源模式、麦克风、触控板等时显示一条简短提示。每种提示都能单独关闭，也不会遮挡全屏游戏。 |
| 联想软件 | 无需卸载即可禁用 Vantage、Legion Zone 和 Legion Space。 |
| 系统托盘 | 鼠标停在图标上查看概况，右键点击切换电源模式。应用可以随 Windows 隐藏启动。 |
| 语言 | 简体中文、英语、越南语、日语、韩语和泰语。在 设置 > 应用行为 > 语言 中切换，安装程序则在右上角选择。 |

## 支持的机型

| 类别 | 系列 | 可用功能 |
|---|---|---|
| 游戏本 | Legion, LOQ, IdeaPad Gaming | 机型支持的全部功能。 |
| 日常本 | ThinkBook, IdeaPad, Slim, Yoga, XiaoXin, Motobook, Lenovo V | 散热模式、电池充电模式、USB 持续供电、键盘背光、Fn 锁定和刷新率。 |
| ThinkPad | ThinkPad (T, X, P, L, E, Z, X1) | Windows 电源模式、电池充电上限、刷新率和系统信息。 |

机型不支持的选项会自动隐藏。

## 截图

| | |
|---|---|
| ![主页](assets/screenshots/home.jpg)<br>**主页**：传感器、电源模式、电池和显卡 | ![电池](assets/screenshots/battery-en.png)<br>**电池**：60 分钟图表、功率、温度和容量 |
| ![设置](assets/screenshots/settings.png)<br>**设置**：语言、开机启动、最小化到托盘 | ![关于设备](assets/screenshots/about.jpg)<br>**关于设备**：型号、存储、电池和网络 |

## 安装

1. 如果 Lenovo Toolkit 正在运行，请先右键点击托盘图标，选择“退出”。
2. 从[最新版](https://github.com/erikpuw/lenovo-toolkit/releases/latest)下载 `lenovo-toolkit-setup-v<ver>-x64.exe`（约 6.4 MB）并运行。
3. 应用需要与联想驱动通信，所以 Windows 会请求管理员权限，请选择“是”。

应用还没有代码签名，首次运行时 SmartScreen 可能提示“Windows 已保护你的电脑”。点击“更多信息”，再点“仍要运行”。

## 命令行（可选）

安装程序会同时安装 `lenovo-toolkit-cli`。几个例子：

```
lenovo-toolkit-cli battery set conservation
lenovo-toolkit-cli power set balance
lenovo-toolkit-cli fan sensors
```

不带参数运行即可列出全部命令。部分命令需要在管理员终端中运行。

## 构建

需要 Windows x64、较新的 Rust 稳定版和 Windows SDK。

```
cargo test --workspace

# 构建安装程序到 dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## 致谢与许可证

本应用的思路以及与联想硬件通信的方式来自 Bartosz Cichecki 的 [LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit)，以及 [LenovoLegionToolkit-Team](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit) 维护的版本，感谢各位作者。本版本由 erikpuw 用 Rust 重写，省去了宏、自动化和单键 RGB 等许多功能。

以 [GNU GPL v3.0](LICENSE) 许可证发布。
