# Aura Studio

一个用 **Rust + Direct2D** 手搓出来的原生 Windows RGB 灯光控制台——单文件独立运行、纯用户态、没有内核驱动，安静藏在系统托盘里帮你管好机箱风扇和显卡灯效。

## 为什么要手搓它？

只是想给机箱调个顺眼的灯，却经常被官方灯控软件劝退：

- 安装包动辄几百 MB，装完后台常驻七八个服务和计划任务；
- 动不动往系统里塞 Ring-0 内核驱动，打游戏时和反作弊撞车、弹窗甚至被踢；
- 界面卡顿、切个颜色还要等半天，很多时候甚至连风扇和显卡的呼吸节拍都对不齐。

**Aura Studio** 就是为了解决这些痛点写的：原生编译（不套 Electron / WebView2），开窗秒开、收进托盘几乎零占用；不碰内核驱动，不影响打游戏；把真正用得上的 3D 机箱预览、同步灯效、试看调色和硬件状态做成一套顺手的桌面工具。

---

## 核心功能一览

- **实时 3D 交互机箱预览**
  - 不用对着「通道 1 / 通道 2」瞎猜哪组灯在哪里——直接点 3D 机箱里的风扇、冷头、灯带或显卡就能切过去调光。
  - 点「编辑机箱布局」可以直接拖拽配件摆成你真实机箱的样子，支持切换风扇安装位（顶部冷排、侧面/底部/前面板进风、后置排风）和显卡横装 / 竖装。
  - 直接拖拽机箱边缘或右下角就能自由缩放长宽比例，也内置了 **紧凑机箱** / **标准中塔** / **宽体海景房** 三档一键比例。
  - 收起预览条、切到其他页面或使用静态/熄灯模式时会自动暂停高频画布重绘，平时不白烧显卡。

- **14 种动态灯效 + 86 套出厂对好节拍的预设**
  - **14 种灯效**：纯色常亮、呼吸渐变、全彩循环、关闭灯光、极光丝绸、三色流光、液态等离子、星空闪烁、彩虹流光、霓虹脉冲、彗星追逐、赛博余烬，以及两种实时联动——**温控光谱**（按显卡温度或 CPU 负载自动变色）和 **声波律动**（通过 Windows WASAPI 随系统音频节拍律动）。
  - **86 套精选预设**：覆盖显卡专属（32 套）、电竞沉浸、专注办公、观影氛围、桌面氛围、极简隐匿、智能联动 7 大场景。
    - 既有整机同步方案，也有风扇与显卡区分层次的 **双区撞色** 方案；
    - 点 **显卡专属** 预设默认只换显卡灯条、不动你调好的机箱风扇（也可以一键点「同步全机」）；
    - 所有呼吸、霓虹脉冲、彗星、星空、声波类预设出厂全部锁齐相位，风扇和显卡同亮同灭，不会各闪各的。
  - 预设页还内置了 **调光指南与最佳搭配**（8 套一键实测方案 + 5 条核心参数甜点说明），第一次玩 ARGB 也能直接套出不刺眼的高级感。

- **色彩工作室 + 试看沙盒 + 一键还原默认**
  - 支持三段配色（主色 / 副色 / 点缀色）、2D HSB 拾色板、色相条、Hex 色值输入、12 个精选色板，以及实时动态波形预览条。
  - 内置 **Gamma 2.2 人眼感知色彩校正**（默认开启），只作用于物理灯珠，解决低亮度下灯珠发白偏色的问题，让真机颜色尽量贴近屏幕所见。
  - 调光怕把桌面闪花？切到 **「仅试看预览」** 沙盒模式，所有颜色和速度改动只在 3D 机箱里模拟，满意了再点 **「应用到设备」** 写入硬件，不满意点「撤销还原」直接取消。
  - 任何时候调歪了，点工具栏的 **「还原默认」** 就能一键退回当前预设的出厂配色和参数。

- **顺手的桌面日常体验**
  - **深色 / 浅色 / 跟随系统** 三套自适应外观主题；
  - **简体中文 / 繁體中文 / English / 日本語** 4 种语言（默认跟随 Windows 系统语言）；
  - 左侧导航栏可平滑收起成窄图标条，小窗口也能舒服排版；
  - 全局快捷键 **`Ctrl + Alt + L`**，无论在游戏全屏还是其他窗口里都能一键开关全机灯光；
  - 原生 Win32 系统托盘常驻：可设置点关闭按钮「隐藏到托盘」或「直接退出」、支持开机静默启动到托盘（`--minimized`）、托盘右键直接切整机或显卡预设；休眠唤醒与 USB 重连自动恢复灯光，Explorer 重启也不会丢托盘图标。

- **纯用户态、零自建内核驱动、不干扰游戏反作弊**
  - 全程只使用 Windows 自带 HID 驱动、NVIDIA 官方用户态接口（NVAPI / NVML）和标准用户态共享内存 / WMI，**不打包、不安装、不加载任何 Ring-0 内核驱动**（无 `WinRing0`、无 `AsIO3`、无 `PawnIO`）。
  - 与 **ACE / Vanguard / EAC / BattlEye / FACEIT** 等主流游戏反作弊零冲突。

---

## 硬件支持情况

| 类别 | 支持范围 | 实现方式 |
| :--- | :--- | :--- |
| **主板 ARGB 控光** | **ASUS Aura USB HID 控制器**<br>原生实测：`TUF GAMING B850M-PLUS WIFI7` (`0B05:1BED`)<br>同时支持主流 Gen1–Gen5 (`0x18F3` / `0x1939` / `0x19AF` / `0x1AA6` / `0x1BED` / `0x1B29`)、老款 (`0x1867` / `0x1872` / `0x18A3` / `0x18A5` / `0x1889`) 及新主板启发式识别 | 纯用户态 Win32 HID 直写（`HidUsb.sys`），无需安装华硕 `LightingService` / Armoury Crate |
| **显卡 RGB 控光** | **NVIDIA RTX 显卡**（已适配耕升 / 影驰 / 同德系 `0x51` 与同德 / 耕升 `0x49`，实测耕升 RTX 5070 Ti `10B0:205C`） | 动态加载官方 `nvapi64.dll` 走 100 kHz I2C；写入前严格校验 PCI ID 与只读 MCU 寄存器指纹，且仅写实时 RAM、不擦写显卡 Flash |
| **显卡温度 / 功耗 / 转速** | **NVIDIA**（完整温度、负载、功耗、显存、每把风扇独立 RPM 与智能停转识别）<br>**AMD Radeon / Intel**（自动兼容基础信息，AMD 额外支持 ADL2 温度/转速） | 官方 `nvml.dll`（零管理员权限），非 N 卡自动回退至 Windows DXGI + 动态 `atiadlxx.dll` |
| **CPU 温度 & 主板/机箱风扇转速** | 各类主板机箱风扇、风冷、水冷泵转速与 CPU 封装温度 | 纯用户态自动对接 **HWiNFO64 共享内存**（推荐，防反作弊冲突）或 **LibreHardwareMonitor / OpenHardwareMonitor WMI** |
| **无兼容硬件体验** | 任意 Windows 10 / 11 电脑 | 内置 **「虚拟演示模式」**（虚拟主板 3 区 + 虚拟 RTX 5070 Ti），无物理设备时自动进入，或在「应用设置」中手动开启，可完整体验 3D 机箱与全部 86 套预设 |

---

## 快速开始 & 编译安装

### 环境要求

- **操作系统**：Windows 10 / 11（64 位）
- **编译工具**：Rust 工具链（`rustup`，支持 Rust 2024 edition）+ Visual Studio C++ Build Tools（MSVC）

### 常用命令（Windows PowerShell）

```powershell
# 1. 运行单元测试（无需连接真实灯控硬件）
cargo test --lib

# 2. 编译 Release 正式版（输出在 target\release\aura-studio.exe）
cargo build --release

# 3. 安装到本机标准用户目录并创建「开始菜单」快捷方式
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1

# 安装完成后顺带直接启动界面
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

如果你只想在后台静默启动到系统托盘（比如测试开机自启效果），可以带 `--minimized` 参数运行：

```powershell
& "$env:LOCALAPPDATA\Programs\AuraStudio\aura-studio.exe" --minimized
```

> **为什么建议用安装脚本装到 `%LOCALAPPDATA%\Programs\AuraStudio`？**
> 1. 直接在开发仓库 `target\release\` 下运行，一方面路径容易因为清理或移动而导致快捷方式 / 开机自启失效；另一方面，部分工作目录或沙盒环境下编译出的 exe 可能继承较低的 NTFS 完整性级别（Low Integrity），导致跨进程读取 HWiNFO64 共享内存或系统集成异常。
> 2. `scripts\install_aura_studio.ps1` 会先安全关闭旧实例，用 `Copy-Item` 在 `%LOCALAPPDATA%\Programs\AuraStudio\aura-studio.exe` 生成继承正常用户权限（Medium Integrity）的副本，并自动更新开始菜单快捷方式 `Aura Studio.lnk`，日后更新覆盖也只需再跑一次脚本。

---

## 常见问题 FAQ

### 1. 为什么软件不直接读取 CPU 温度和主板/机箱风扇转速？

Windows 默认不允许普通用户态程序直接访问主板上的 SuperIO 测速芯片（例如 Nuvoton NCT6701D）。想要软件自己「直接读」，唯一办法就是往系统里塞 `WinRing0` 之类的高权限 Ring-0 内核驱动——这类驱动不仅有安全隐患，还极容易被游戏反作弊拦截或导致蓝屏。

Aura Studio 坚持**零自建内核驱动**，把底层传感器读取交给用户自己信任的工具，只从用户态安全地拿结果。顺带一提：如果你的机箱风扇接在普通的 1 分 3 无源 PWM 分线器上，因为只有主风扇接回了 Pin 3 测速线，物理上每个主板接口本来也最多只能读出 1 个代表转速。

### 2. 怎么配合 HWiNFO64 显示 CPU 温度和机箱风扇转速？

1. 启动 **HWiNFO64**，勾选 **「仅传感器（Sensors-only）」** 运行；
2. 打开 HWiNFO64 设置，勾选 **「共享内存支持（Shared Memory Support）」**（免费版或 Pro 版均可）；
3. 回到 Aura Studio 的 **「设备信息」** 页面，点右上角 **「刷新设备」**，就会立即自动读取 CPU 封装温度和主板各个风扇/水冷泵转速（耗时 `< 0.05 ms`，零反作弊冲突）。

如果你平时用 **LibreHardwareMonitor**（或 OpenHardwareMonitor），保持它在后台运行即可，Aura Studio 也会自动通过 WMI 读取。

### 3. 灯光闪烁或被抢控制权怎么办？怎么停用华硕 LightingService？

如果你电脑里之前装过华硕 Armoury Crate（奥创）或 Aura Sync，它的后台服务 `LightingService` 会和 Aura Studio 同时往同一个 USB HID 控制器写数据，导致灯光闪烁。

- **临时快速处理**：Aura Studio 检测到冲突时会在窗口顶部弹出提示条，直接点 **「停止 LightingService」** 即可（也可在「应用设置 → 硬件诊断与冲突防护」里操作；停止系统服务需要管理员权限）。
- **彻底停用且 100% 可逆**（推荐）：以**管理员身份**打开 PowerShell，运行项目自带的切换脚本（不会卸载任何华硕软件，执行前会自动把原服务状态备份到 `%APPDATA%\AuraStudio\asus_switch_backup.json`）：

```powershell
# 查看当前华硕服务状态（只读，无需管理员）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1

# 仅停用灯控冲突服务（LightingService / GameSDK Service），保留奥创其余功能
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# 停用全部华硕后台服务与计划任务（主板 BIOS Q-Fan 仍会正常温控风扇；加 -KeepFanControl 可保留华硕风扇服务）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# 随时一键完美恢复所有华硕服务与计划任务到原本状态
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

### 4. 配置文件保存在哪？重装系统怎么备份？

全部配置（灯效参数、自定义预设、3D 机箱比例与配件布局、灯珠校准数量、主题和语言偏好）都保存在同一个纯文本 JSON 文件里：

```text
%APPDATA%\AuraStudio\config.json
```

换机或重装系统时，直接备份这一个文件即可。

---

## 目录结构速览

```text
aura-studio/
├── assets/
│   ├── icon.ico                    # Windows 程序与系统托盘图标（编译期嵌入 Resource ID 1）
│   └── logo.png                    # 标题栏与关于页使用的应用图标
├── scripts/
│   ├── install_aura_studio.ps1     # 复制安装到 %LOCALAPPDATA%\Programs\AuraStudio 并创建快捷方式
│   └── switch_from_asus.ps1        # 可逆的华硕 Aura / Armoury Crate 后台服务停用与恢复脚本
├── src/
│   ├── main.rs                     # Windows GUI 入口（无黑框控制台）
│   ├── lib.rs                      # 应用根组件、托盘命令分发、Ctrl+Alt+L 全局快捷键、单实例唤醒
│   ├── store.rs                    # NSH 响应式状态仓库、试看沙盒草稿、预设还原基线与异步设备刷新
│   ├── i18n.rs                     # 4 语言本地化词库（简中 / 繁中 / EN / JP）与系统语言联动
│   ├── tray_win32.rs               # 独立线程原生 Win32 托盘、右键预设菜单、休眠唤醒与 USB 重连监听
│   ├── hal/                        # 硬件抽象层：ASUS Aura USB HID、NVIDIA NVAPI I2C、虚拟演示设备
│   ├── engine/                     # 后台 30 FPS 灯光引擎、14 种灯效、Gamma 2.2 LUT、86 套预设、配置迁移与冲突防护
│   ├── telemetry/                  # 纯用户态遥测：NVML / AMD ADL / DXGI、CPU/内存、HWiNFO64 SM2 / LHM WMI、WASAPI 音频
│   └── ui/                         # 标题栏、可收缩侧边栏、3D 交互机箱画布与 4 个主页面（灯光编辑/预设/设备/设置）
├── build.rs                        # Windows 图标与版本资源嵌入脚本
├── Cargo.toml                      # Rust 2024 项目配置与依赖清单
├── README.md                       # 用户说明文档
└── AGENTS.md                       # 开发者与 AI Agent 工程架构与约束指南
```
