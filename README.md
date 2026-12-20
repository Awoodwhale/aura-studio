<div align="center">

<img src="assets/logo.png" alt="Aura Studio Logo" width="112" />

<h1>Aura Studio</h1>

<p>
  <strong>轻量、原生、零内核驱动的 Windows ARGB 灯光控制台</strong><br />
  告别几百 MB 臃肿主板灯控套件，不和游戏反作弊打架
</p>

<p>
  <a href="https://github.com/Awoodwhale/aura-studio/releases/latest"><img src="https://img.shields.io/github/v/release/Awoodwhale/aura-studio?style=flat-square&color=06B6D4&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-2024_Edition-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-10_%2F_11_x64-0078D4?style=flat-square" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/UI-Direct2D_Native-06B6D4?style=flat-square" alt="Direct2D Native" />
  <img src="https://img.shields.io/badge/Architecture-Pure_User--Mode-10B981?style=flat-square" alt="Pure User-Mode" />
  <img src="https://img.shields.io/badge/Anti--Cheat-Safe-22C55E?style=flat-square" alt="Anti-Cheat Safe" />
  <img src="https://img.shields.io/badge/Presets-86_Curated-8B5CF6?style=flat-square" alt="86 Presets" />
  <img src="https://img.shields.io/badge/i18n-4_Languages-EC4899?style=flat-square" alt="4 Languages" />
</p>

<p>
  <a href="#why">为什么用它</a> ·
  <a href="#screenshots">界面预览</a> ·
  <a href="#features">核心亮点</a> ·
  <a href="#hardware">硬件支持</a> ·
  <a href="#quickstart">快速安装</a> ·
  <a href="#faq">常见问题</a> ·
  <a href="#dev">开发文档</a>
</p>

<br />

<img src="docs/assets/hero-banner.jpg" alt="Aura Studio — Synchronized Panoramic ARGB Rig" width="100%" />

<sub><em>全景海景房 6 把 ARGB 风扇 + RTX 显卡同步「蒸汽波日落」流光（此 16:9 渲染图亦位于 <code>docs/assets/hero-banner.jpg</code>，可直接作为 GitHub Social Preview 封面）</em></sub>

<br /><br />

<img src="docs/screenshots/studio-dark.png" alt="Aura Studio Dark Mode — Lighting Studio" width="100%" />

<sub><em>Aura Studio 原生 Direct2D 桌面界面（深色模式 · 灯光编辑页 · 实时 3D 交互机箱与 14 种灯效模式）</em></sub>

</div>

---

<a id="why"></a>
## 为什么用 Aura Studio？

只是想给机箱调个顺眼的灯，却常常被传统大厂灯控套件劝退：动辄几百 MB 安装包、后台常驻七八个服务和计划任务、塞入 Ring-0 内核驱动导致打游戏被反作弊拦截，甚至连风扇和显卡的呼吸节拍都对不齐。

**Aura Studio** 用纯 **Rust + Direct2D** 原生重写了整套体验——不套 Electron / WebView2，不碰任何 Ring-0 内核驱动，安静藏在系统托盘里，把真正顺手的 3D 机箱预览、同步灯效、试看沙盒和硬件状态一次配齐。

| 对比维度 | 传统主板 / 显卡官方灯控套件 | Aura Studio |
| :--- | :--- | :--- |
| **安装体量与后台驻留** | 数百 MB 至数 GB，常驻 7–10 个后台服务、遥测与计划任务 | **单文件独立运行**，收进系统托盘几乎零 CPU / GPU 占用 |
| **内核驱动与游戏反作弊** | 常见内置 `WinRing0` / `AsIO3` 等 Ring-0 驱动，易与反作弊冲突或蓝屏 | **100% 纯用户态、零自建内核驱动**，与 ACE / Vanguard / EAC / BattlEye / FACEIT 零冲突 |
| **框架与启动速度** | 多为重型 WebView / Electron 壳，开窗慢、吃内存、切色卡顿 | **原生 Rust + Direct2D 渲染**，开窗秒开，收起预览或切页自动停帧 |
| **多设备灯效同步** | 主板风扇与显卡各闪各的，呼吸/脉冲相位经常错位 | **30 FPS 统一时间基准**，86 套内置预设出厂锁齐相位，同亮同灭 |
| **调光直观程度** | 对着「通道 1 / 通道 2」盲调，调歪了很难退回 | **3D 交互机箱直点调光** + **试看沙盒** + **一键还原预设默认** |
| **跨硬件生态** | 主板、显卡各自装一套，服务互相抢控导致灯珠乱闪 | **华硕主板 ARGB + NVIDIA RTX 显卡一站统管**，内置冲突防护与无硬件演示模式 |

---

<a id="screenshots"></a>
## 界面预览

### 深色 / 浅色双主题自适应（灯光编辑）

完美适配 Windows 11 无边框标题栏与系统外观，支持 **深色 / 浅色 / 跟随系统** 即时无缝切换；左侧导航栏可平滑收起为 `64px` 图标条，小窗口也能舒适排版。

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-dark.png" alt="Aura Studio 深色模式 — 灯光编辑" width="100%" /><br />
      <sub><strong>深色模式（Dark）</strong> · 夜间桌面低眩光，3D 机箱光效与 14 种灯效模式一目了然</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-light.png" alt="Aura Studio 浅色模式 — 灯光编辑" width="100%" /><br />
      <sub><strong>浅色模式（Light）</strong> · 清爽高对比浅色表面，白天办公自然融入 Windows 11</sub>
    </td>
  </tr>
</table>

### 精选预设画廊（86 套锁齐相位主题 + 调光指南）

内置 **86 套** 设计师调校方案，覆盖 **显卡专属（32 套）**、电竞沉浸、专注办公、观影氛围、桌面氛围、极简隐匿、智能联动 7 大场景；所有呼吸、霓虹脉冲、彗星、深空星尘、声波类预设出厂全部锁齐相位，同时附带 **「调光指南与最佳搭配」**。

<div align="center">
  <img src="docs/screenshots/presets.png" alt="Aura Studio 精选预设画廊" width="100%" /><br />
  <sub><strong>精选预设页</strong> · 实时色板预览、场景筛选胶囊、一键「仅显卡」应用与自定义方案保存</sub>
</div>

### 设备遥测 & 应用设置

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices.png" alt="Aura Studio 设备信息与实时遥测" width="100%" /><br />
      <sub><strong>设备信息</strong> · 零管理员权限直读 RTX 5070 Ti 温度 / 负载 / 功耗 / 显存与独立风扇转速，以及 CPU / 内存与 ARGB 区域管理</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings.png" alt="Aura Studio 应用设置与诊断" width="100%" /><br />
      <sub><strong>应用设置</strong> · 主题与 4 语言切换、关闭行为、开机静默托盘、<code>Ctrl+Alt+L</code> 快捷键、Gamma 2.2 与冲突诊断</sub>
    </td>
  </tr>
</table>

---

<a id="features"></a>
## 核心亮点

- **实时 3D 交互机箱预览**
  - 不用对着「通道 1 / 通道 2」瞎猜哪组灯在哪里——直接点击 3D 机箱里的风扇、冷头、灯带或显卡即可选中调光。
  - 点击 **「编辑机箱布局」** 可直接拖拽配件摆成你真实机箱的模样，自由切换风扇安装位（顶部冷排、侧面/底部/前面板进风、后置排风）与显卡横装 / 竖装。
  - 拖拽机箱边缘可无级缩放长宽比例，也内置 **紧凑机箱** / **标准中塔** / **宽体海景房** 三档一键比例，所有机箱风扇统一按真实 120mm 比例绘制。
  - 收起预览条、切换到其他页面或处于静态 / 熄灯模式时自动暂停高频画布重绘，平时不白烧显卡。

- **14 种动态灯效 + 86 套出厂对好节拍的预设**
  - **14 种灯效**：
    - *基础*：纯色常亮、呼吸渐变、全彩循环、关闭灯光
    - *氛围*：极光丝绸、流光渐变、液态等离子、深空星尘
    - *动感*：彩虹波浪、霓虹脉冲、彗星追逐、赛博余烬
    - *联动*：**温控光谱**（随显卡温度或 CPU 负载平滑变色）、**声波律动**（通过 Windows WASAPI 随系统音频节拍律动）
  - **86 套精选预设**：既有整机同频同步方案，也有风扇与显卡分层撞色的 **双区组合**；点选 **显卡专属** 预设默认只换显卡灯条不动机箱风扇（亦可一键「同步全机」）；所有脉冲 / 呼吸 / 彗星 / 星尘 / 声波类预设出厂全部锁齐相位。
  - 内置 **「调光指南与最佳搭配」**（8 套实测推荐方案 + 5 条甜点参数原则），新手也能直接套出柔和高级的光感。

- **色彩工作室 + 试看沙盒 + 一键还原默认**
  - 完整三段配色（主色 / 副色 / 点缀色）、2D HSB 拾色板、色相条、Hex 色值输入、12 个精选色板与实时波形预览条。
  - 默认开启 **Gamma 2.2 人眼感知色彩校正**（仅作用于物理灯珠，不影响屏幕预览），有效消除低亮度下 ARGB 灯珠发白偏色问题。
  - 调光怕把桌面闪花？切到 **「仅试看预览」** 沙盒模式，所有配色与速度改动仅在 3D 机箱内实时模拟，满意后点 **「应用到设备」** 写入硬件，不满意直接「撤销还原」。
  - 随时点击工具栏 **「还原默认」** 一键退回当前预设的出厂配色与参数。

- **纯用户态架构 & 防反作弊冲突**
  - 全程仅依赖 Windows 自带 `HidUsb.sys`、NVIDIA 官方用户态 `nvapi64.dll` / `nvml.dll`、DXGI / ADL2 与标准用户态共享内存 / WMI，**绝不打包、安装或加载任何 Ring-0 内核驱动**。
  - 与 **ACE / Vanguard / EAC / BattlEye / FACEIT** 等主流游戏反作弊零冲突；内置华硕 `LightingService` 冲突守护与 100% 可逆的命令行切换脚本。

- **顺手的原生桌面日常体验**
  - **深色 / 浅色 / 跟随系统** 三套主题 + **简体中文 / 繁體中文 / English / 日本語** 4 种界面语言（默认跟随 Windows 语言）。
  - 全局快捷键 **`Ctrl + Alt + L`**，无论在全屏游戏还是任何窗口里都能一键开关全机灯光。
  - 原生 Win32 系统托盘常驻：可自定义点击关闭按钮「隐藏到托盘」或「直接退出」、支持开机静默启动（`--minimized`）、托盘右键快捷切换整机或显卡预设；休眠唤醒 / USB 重连自动恢复灯光，Explorer 重启也不会丢托盘图标。

---

<a id="hardware"></a>
## 硬件支持与传感器矩阵

| 类别 | 支持范围 | 实现方式（全链路纯用户态） |
| :--- | :--- | :--- |
| **主板 ARGB 控光** | **ASUS Aura USB HID 控制器**<br>原生实测：`TUF GAMING B850M-PLUS WIFI7` (`0B05:1BED`)<br>覆盖 Gen1–Gen5 (`0x18F3` / `0x1939` / `0x19AF` / `0x1AA6` / `0x1BED` / `0x1B29`)、老款 (`0x1867` / `0x1872` / `0x18A3` / `0x18A5` / `0x1889`) 及新主板启发式发现 | Win32 HID 直写（`HidUsb.sys`），无需安装华硕 `LightingService` / Armoury Crate |
| **显卡 RGB 控光** | **NVIDIA RTX 显卡**（耕升 / 影驰 / 同德系 `0x51` 与同德 / 耕升 `0x49`，原生实测耕升 RTX 5070 Ti `10B0:205C`） | 动态加载官方 `nvapi64.dll` 走 100 kHz I2C；写入前严格校验 PCI ID 与只读 MCU 寄存器指纹，仅写实时 RAM、不擦写显卡 Flash |
| **显卡实时遥测** | **NVIDIA**（温度、负载、功耗、显存、每把风扇独立 RPM 与智能停转识别）<br>**AMD Radeon / Intel**（自动兼容基础信息，AMD 支持 ADL2 温度与转速） | 官方 `nvml.dll`（零管理员权限），非 N 卡自动回退至 Windows DXGI + 动态 `atiadlxx.dll` |
| **CPU 温度 & 机箱风扇转速** | 各类主板机箱风扇、风冷、水冷泵转速与 CPU 封装温度 | 自动对接 **HWiNFO64 SM2 共享内存**（推荐，`< 0.05 ms`、零反作弊冲突）或 **LibreHardwareMonitor / OpenHardwareMonitor WMI** |
| **无硬件离线体验** | 任意 Windows 10 / 11（64 位）电脑 | 内置 **「虚拟演示模式」**（虚拟主板 3 区 + 虚拟 RTX 5070 Ti），无物理设备时自动激活，或在「应用设置」中手动开启 |

---

<a id="quickstart"></a>
## 快速开始 & 安装

### 方式 A：直接下载 `v1.0.0` 预编译包（推荐，开箱即用）

无需安装 Rust 工具链或任何额外运行库，直接前往 [**GitHub Releases 最新版本**](https://github.com/Awoodwhale/aura-studio/releases/latest) 下载：

- **单文件便携版（`aura-studio-v1.0.0-windows-x64.exe`）**：下载后双击即可运行，无须安装。
- **完整便携包（`aura-studio-v1.0.0-windows-x64.zip`）**：内含主程序、`README.md`、本机安装脚本与华硕服务切换脚本。解压后可直接运行 `aura-studio.exe`，或执行安装脚本一键部署到 `%LOCALAPPDATA%\Programs\AuraStudio` 并创建「开始菜单」快捷方式：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

> 发布页随附 `SHA256SUMS.txt`，可在 PowerShell 中运行 `Get-FileHash .\aura-studio-v1.0.0-windows-x64.exe -Algorithm SHA256` 核对文件完整性。

### 方式 B：从源码编译安装

#### 环境要求

- **操作系统**：Windows 10 / 11（64 位）
- **编译工具**：Rust 工具链（`rustup`，支持 Rust 2024 edition）+ Visual Studio C++ Build Tools（MSVC）

#### 常用命令（Windows PowerShell）

```powershell
# 1. 运行单元测试（无需连接真实灯控硬件）
cargo test --lib

# 2. 编译 Release 正式版（输出至 target\release\aura-studio.exe）
cargo build --release

# 3. 安装到本机标准用户目录并创建「开始菜单」快捷方式
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1

# 安装完成后顺带直接启动主界面
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

静默启动到系统托盘（不弹出主窗口，适合开机自启或后台常驻）：

```powershell
& "$env:LOCALAPPDATA\Programs\AuraStudio\aura-studio.exe" --minimized
```

> **为什么推荐用安装脚本装到 `%LOCALAPPDATA%\Programs\AuraStudio`？**
> 1. 直接在开发仓库 `target\release\` 运行时，清理构建或移动目录容易让快捷方式和开机自启失效；部分沙盒/工作目录下生成的二进制还可能继承较低的 NTFS 完整性级别（Low Integrity），影响跨进程读取 HWiNFO64 共享内存。
> 2. `scripts\install_aura_studio.ps1` 会安全停止旧进程，通过 `Copy-Item` 在 `%LOCALAPPDATA%\Programs\AuraStudio\aura-studio.exe` 生成标准 Medium Integrity 副本，并自动更新「开始菜单」快捷方式 `Aura Studio.lnk`，后续升级覆盖也只需重跑一次脚本。

### 3 步开启 CPU 温度与主板/机箱风扇遥测（HWiNFO64）

1. 启动 **HWiNFO64**，勾选 **「仅传感器（Sensors-only）」** 运行；
2. 打开 HWiNFO64 设置，开启 **「共享内存支持（Shared Memory Support）」**（免费版 / Pro 版均支持）；
3. 回到 Aura Studio 的 **「设备信息」** 页点击右上角 **「刷新设备」**，即可立即读取 CPU 封装温度与主板各路风扇 / 水冷泵转速（耗时 `< 0.05 ms`，零反作弊冲突）。

---

<a id="faq"></a>
## 常见问题 FAQ

<details>
<summary><strong>1. 为什么软件不直接读取 CPU 温度和主板/机箱风扇转速？</strong></summary>
<br />

Windows 默认阻止普通用户态程序直接读写主板上的 SuperIO 测速芯片（如 Nuvoton NCT6701D）。想要由灯控软件自己「直接读」，唯一手段就是向系统塞入 `WinRing0` 这类高权限 Ring-0 内核驱动——不仅存在安全隐患，还极易被游戏反作弊拦截或引发蓝屏。

Aura Studio 坚持**零自建内核驱动**，把底层传感器读取交给用户信任的专业监控工具，自己只在用户态安全读取结果。顺带一提：若多把机箱风扇接在普通 1 分 3 无源 PWM 分线器上，由于仅主风扇接回 Pin 3 测速针脚，物理上每个主板接口本来也最多只能读出 1 个代表转速。

</details>

<details>
<summary><strong>2. 除了 HWiNFO64，还支持 LibreHardwareMonitor 吗？</strong></summary>
<br />

支持。如果你平时习惯在后台运行 **LibreHardwareMonitor**（或 OpenHardwareMonitor），保持其运行后回到 Aura Studio **「设备信息」** 页点击 **「刷新设备」**，程序会自动通过标准 WMI 读取 CPU 温度和主板风扇转速，无需额外配置。

</details>

<details>
<summary><strong>3. 灯光闪烁或被抢控制权怎么办？如何 100% 可逆地停用华硕 LightingService？</strong></summary>
<br />

如果电脑里装过华硕 Armoury Crate（奥创）或 Aura Sync，它的后台服务 `LightingService` 会与 Aura Studio 同时向同一个 USB HID 控制器写入数据，导致灯光闪烁。

- **临时快速处理**：Aura Studio 检测到冲突时会在窗口顶部弹出提醒条，点击 **「停止 LightingService」** 即可（也可在「应用设置 → 硬件诊断与冲突防护」中操作；停止系统服务需管理员权限）。
- **彻底停用且 100% 可逆**（推荐）：以**管理员身份**打开 PowerShell 运行项目自带的切换脚本（不会卸载任何华硕软件，执行前会自动把原服务状态备份到 `%APPDATA%\AuraStudio\asus_switch_backup.json`）：

```powershell
# 查看当前华硕服务状态（只读，无需管理员）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1

# 仅停用灯控冲突服务（LightingService / GameSDK Service），保留奥创其余功能
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# 停用全部华硕后台服务与计划任务（BIOS Q-Fan 温控不受影响；加 -KeepFanControl 可保留华硕风扇服务）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# 随时一键完美恢复所有华硕服务与计划任务到原本状态
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

</details>

<details>
<summary><strong>4. 配置文件保存在哪里？换机或重装系统怎么备份？</strong></summary>
<br />

全部配置（灯效参数、自定义预设、3D 机箱比例与配件布局、灯珠校准数量、主题和语言偏好）都保存在同一个纯文本 JSON 文件里：

```text
%APPDATA%\AuraStudio\config.json
```

换机或重装系统时，直接备份并还原这一个文件即可。

</details>

<details>
<summary><strong>5. 没有华硕主板或支持 I2C 的 RTX 显卡也能体验吗？</strong></summary>
<br />

可以。程序内置完整的 **「虚拟演示模式」**（包含 3 路虚拟主板 ARGB 区域 + 1 张虚拟 RTX 5070 Ti）。未检测到兼容硬件时会自动进入演示模式，也可以在 **「应用设置 → 渲染与性能」** 中随时手动开关，完整体验 3D 机箱交互与全部 86 套预设。

</details>

---

<a id="dev"></a>
## 系统架构 & 工程文档

### 纯用户态系统架构

```mermaid
flowchart LR
    subgraph UI["原生桌面层 (Windows User-Mode)"]
        NSH["NSH Direct2D UI (3D 机箱与 4 页面)"]
        TRAY["Win32 系统托盘 + Ctrl+Alt+L"]
    end

    subgraph CORE["状态与渲染核心"]
        STORE["AppStore Signals (实时同步与试看沙盒)"]
        ENGINE["AuraEngine (30 FPS 灯效 / Gamma 2.2 / 86 预设)"]
    end

    subgraph HAL["硬件抽象层 (零内核驱动 HAL)"]
        ASUS["ASUS Aura USB HID (HidUsb.sys)"]
        NVAPI["NVIDIA NVAPI I2C (nvapi64.dll)"]
        DEMO["Virtual Demo 虚拟演示控制器"]
    end

    subgraph TELEM["纯用户态传感器遥测"]
        GPU["NVML / DXGI / ADL2 (显卡温度与转速)"]
        AUDIO["WASAPI 回环音频 (声波律动)"]
        SENS["HWiNFO64 SM2 / LHM WMI (CPU 与机箱风扇)"]
    end

    NSH <--> STORE
    TRAY --> STORE
    STORE <--> ENGINE
    ENGINE --> ASUS
    ENGINE --> NVAPI
    ENGINE --> DEMO
    GPU --> ENGINE
    AUDIO --> ENGINE
    SENS --> ENGINE
    ENGINE -.->|"1 Hz 状态与遥测快照"| STORE
```

### 工程文档导航

如果你想深入理解内部设计、二次开发界面或适配新的主板 / 显卡灯光协议，请查阅以下结构化工程文档：

| 文档 | 内容说明 |
| :--- | :--- |
| **[docs/README.md](docs/README.md)** | 文档总索引、阅读路线图与资产目录约定 |
| **[docs/architecture.md](docs/architecture.md)** | 系统分层架构、OS 线程并发模型、同步原语与生命周期 |
| **[docs/ui-design.md](docs/ui-design.md)** | 自适应深/浅色设计 Token、Direct2D 性能规范与 3D 机箱渲染规格 |
| **[docs/frontend-backend-protocol.md](docs/frontend-backend-protocol.md)** | 前后端状态管理、试看沙盒 / 异步刷新 / 托盘交互协议与 `config.json` Schema |
| **[docs/hardware-protocols.md](docs/hardware-protocols.md)** | ASUS HID / NVIDIA NVAPI I2C 通信协议、用户态遥测与反作弊安全护栏 |
| **[AGENTS.md](AGENTS.md)** | 开发者与 AI Agent 协作手册、硬件写入安全红线与编码规范 |

### 目录结构速览

```text
aura-studio/
├── assets/
│   ├── icon.ico                    # Windows 程序与系统托盘图标（编译期嵌入 Resource ID 1）
│   └── logo.png                    # 标题栏与关于页共用的应用图标（256×256 PNG）
├── docs/
│   ├── README.md                   # 工程文档总索引
│   ├── architecture.md             # 系统架构与线程并发模型
│   ├── ui-design.md                # UI 设计规范与 3D 机箱渲染规格
│   ├── frontend-backend-protocol.md# 前后端状态管理与事件交互协议
│   ├── hardware-protocols.md       # 硬件通信协议、传感器遥测与反作弊安全说明
│   ├── assets/
│   │   └── hero-banner.jpg         # 16:9 硬件视觉横幅（亦可用作 GitHub Social Preview）
│   └── screenshots/                # 真实原生界面截图（深/浅色编辑页、预设、设备、设置）
├── scripts/
│   ├── install_aura_studio.ps1     # 复制安装到 %LOCALAPPDATA%\Programs\AuraStudio 并创建快捷方式
│   └── switch_from_asus.ps1        # 100% 可逆的华硕 Aura / Armoury Crate 服务停用与恢复脚本
├── src/
│   ├── main.rs                     # Windows GUI 入口（无黑框控制台）
│   ├── lib.rs                      # 应用根组件、托盘命令分发、Ctrl+Alt+L 全局快捷键、单实例唤醒
│   ├── store.rs                    # NSH 响应式状态仓库、试看沙盒草稿、预设还原基线与异步设备刷新
│   ├── i18n.rs                     # 4 语言本地化词库（简中 / 繁中 / EN / JP）与系统语言联动
│   ├── tray_win32.rs               # 独立线程原生 Win32 托盘、右键预设菜单、休眠唤醒与 USB 重连监听
│   ├── hal/                        # 硬件抽象层：ASUS Aura USB HID、NVIDIA NVAPI I2C、虚拟演示设备
│   ├── engine/                     # 后台 30 FPS 灯光引擎、14 种灯效、Gamma 2.2 LUT、86 套预设、冲突防护
│   ├── telemetry/                  # 纯用户态遥测：NVML / AMD ADL / DXGI、CPU/内存、HWiNFO64 SM2 / LHM WMI、WASAPI
│   └── ui/                         # 标题栏、可收缩侧边栏、3D 交互机箱画布与 4 个主页面
├── build.rs                        # Windows 图标与版本资源嵌入脚本
├── Cargo.toml                      # Rust 2024 项目配置与依赖清单
├── README.md                       # 项目展示与用户指南
├── AGENTS.md                       # 开发者与 AI Agent 协作手册与硬件安全守则
└── CLAUDE.md                       # AI 工具入口指针（@AGENTS.md）
```

---

<div align="center">
  <sub>Built with <strong>Rust + Direct2D</strong> · Pure User-Mode · Zero Kernel Drivers</sub>
</div>
