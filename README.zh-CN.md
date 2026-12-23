<div align="center">

[English](README.md) · **[简体中文](README.zh-CN.md)** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md)

<br />

<img src="assets/logo.png" alt="Aura Studio Logo" width="112" />

<h1>Aura Studio</h1>

<p>
  <strong>轻量、原生的 Windows ARGB 灯光控制台，默认纯用户态运行</strong><br />
  用 Rust + Direct2D 编写，不套 Electron，不打包内核驱动，默认不与游戏反作弊冲突
</p>

<p>
  <a href="https://github.com/Awoodwhale/aura-studio/releases/latest"><img src="https://img.shields.io/github/v/release/Awoodwhale/aura-studio?style=flat-square&color=06B6D4&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-2024_Edition-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-10_%2F_11_x64-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/UI-Direct2D_Native-06B6D4?style=flat-square" alt="Direct2D Native" />
  <img src="https://img.shields.io/badge/Default-Pure_User--Mode-10B981?style=flat-square" alt="默认纯用户态" />
  <img src="https://img.shields.io/badge/Anti--Cheat-Safe_by_Default-22C55E?style=flat-square" alt="默认反作弊安全" />
  <img src="https://img.shields.io/badge/Presets-128_Built--in-8B5CF6?style=flat-square" alt="128 套内置预设" />
  <img src="https://img.shields.io/badge/UI_Languages-4-EC4899?style=flat-square" alt="4 种界面语言" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MITNC--1.0-6366F1?style=flat-square" alt="MITNC-1.0 协议" /></a>
</p>

<p>
  <a href="#why">为什么做它</a> ·
  <a href="#screenshots">界面截图</a> ·
  <a href="#features">主要功能</a> ·
  <a href="#hardware">硬件与传感器</a> ·
  <a href="#quickstart">安装与使用</a> ·
  <a href="#faq">常见问题</a> ·
  <a href="#dev">架构与文档</a>
</p>

<br />

<img src="docs/assets/hero-banner.jpg" alt="Aura Studio — 6 把 ARGB 风扇与 RTX 显卡同步蒸汽波日落灯效" width="100%" />

<sub><em>海景房 6 把 ARGB 风扇与 RTX 显卡同步运行「蒸汽波日落」灯效。</em></sub>

<br /><br />

<img src="docs/screenshots/studio-dark.png" alt="Aura Studio 深色模式 — 灯光编辑页" width="100%" />

<sub><em>原生 Direct2D 桌面界面（深色模式）：360° 3D 环绕机箱预览与 14 种灯效模式。</em></sub>

</div>

---

<a id="why"></a>
## 为什么做 Aura Studio？

只想给机箱调个舒服的灯光，但主板和显卡官方灯控往往动辄几百 MB 安装包，后台常驻七八个服务和计划任务，还经常塞入 Ring-0 内核驱动跟游戏反作弊打架，结果连机箱风扇和显卡的呼吸节拍都对不齐。

**Aura Studio** 是一个单文件运行的 **Rust + Direct2D** 原生桌面程序。不依赖 Electron 或 WebView2，不捆绑任何 `.sys` 内核驱动，收进系统托盘后几乎不占 CPU 和显卡资源。

| 对比项 | 常见主板 / 显卡官方灯控 | Aura Studio |
| :--- | :--- | :--- |
| **体积与后台开销** | 数百 MB 到数 GB，常驻 7–10 个服务、遥测与计划任务 | **单文件独立运行**，收进托盘后自动停止界面重绘与遥测轮询 |
| **内核驱动与反作弊** | 普遍自带 `WinRing0` / `AsIO3` 等 Ring-0 驱动，容易触发反作弊拦截或蓝屏 | **默认 100% 纯用户态**（`pawnio_enabled = false`），不加载内核驱动，兼容 ACE / Vanguard / FACEIT / EAC / BattlEye |
| **界面框架与响应** | 多为 WebView / Electron 套壳，开窗慢、内存占用高、调色掉帧 | **原生 Rust + Direct2D**，秒开窗口；收起预览或切走页面即停止画布重绘 |
| **多设备节拍同步** | 主板风扇与显卡各自计时，呼吸和脉冲相位经常越跑越歪 | **统一 30 FPS 时钟基准**，128 套内置预设出厂对齐风扇与显卡相位 |
| **调光操作** | 对着「通道 1 / 通道 2」盲调，改乱了不好退回 | **360° 3D 环绕机箱直点** + **仅试看预览沙盒** + **一键还原预设默认** |
| **跨硬件控制** | 主板、显卡各装一套软件，后台服务互相抢控导致灯珠闪烁 | **同一控制台管理华硕主板 ARGB 与支持的 NVIDIA RTX 显卡**，内置无硬件演示模式 |

---

<a id="screenshots"></a>
## 界面截图

### 深色 / 浅色双主题（灯光编辑）

采用主屏居中启动的 Windows 11 原生无边框窗口（`40pt` 标题栏），支持 **深色 / 浅色 / 跟随系统** 即时切换，左侧导航栏可收起为 `64px` 图标条。纯 Rust 3D 环绕机箱会根据主题自动切换外观：**深色模式呈现曜石黑装机，浅色模式切换为纯白海景房装机**。

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-dark.png" alt="Aura Studio 深色模式 — 灯光编辑" width="100%" /><br />
      <sub><strong>深色模式（Dark）</strong> · 夜间低眩光，曜石黑 3D 环绕机箱预览与 14 种灯效模式</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-light.png" alt="Aura Studio 浅色模式 — 灯光编辑" width="100%" /><br />
      <sub><strong>浅色模式（Light）</strong> · 清爽高对比浅色表面，纯白海景房 3D 机箱预览</sub>
    </td>
  </tr>
</table>

### 预设画廊（128 套内置方案 & 调光指南）

内置 **128 套** 预设，包含 **78 套整机 / 风扇 / 双区撞色方案** 与 **50 套显卡专属 RTX 方案**（覆盖 7 大场景分类），并附带 **「调光指南」**（8 套实测搭配 + 5 条调参建议）。所有呼吸、脉冲、彗星、星尘、声波类预设出厂锁齐相位，自定义预设支持 **卡片内就地重命名**。

<div align="center">
  <img src="docs/screenshots/presets.png" alt="Aura Studio 预设画廊" width="100%" /><br />
  <sub><strong>预设页</strong> · 色板实时预览、分类筛选、显卡单独应用与自定义预设保存 / 就地重命名</sub>
</div>

### 设备遥测、水冷泵速与 BIOS 调速曲线

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices.png" alt="Aura Studio 设备信息与散热遥测" width="100%" /><br />
      <sub><strong>设备信息与实时散热</strong> · 免管理员读取 RTX 显卡遥测、<code>AIO_PUMP</code> 水冷泵速与机箱风扇 RPM/PWM 占空比，以及空闲接口状态</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices-curves.png" alt="Aura Studio 只读 BIOS 风扇调速曲线" width="100%" /><br />
      <sub><strong>只读 BIOS 调速曲线</strong> · 完整 10 点 Nuvoton SmartFan IV 与华硕 BIOS Q-Fan <code>20°C–100°C</code> 温控曲线及实时 CPU 温度标线</sub>
    </td>
  </tr>
</table>

### 字体排版、设置与独立关于页

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings.png" alt="Aura Studio 字体排版与应用设置" width="100%" /><br />
      <sub><strong>常规偏好与字体排版</strong> · 主题与 4 种语言、可自定义全局快捷键录制器、5 套精选字体、<code>80%–135%</code> 连续字号滑块及本地字体导入</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings-about.png" alt="Aura Studio 独立关于应用页" width="100%" /><br />
      <sub><strong>独立「关于应用」页</strong> · 侧边栏第 5 页开源展示，包含版本与遥测状态徽章、GitHub / 发行版 / 问题反馈快捷入口、6 项核心能力卡片与硬件兼容矩阵</sub>
    </td>
  </tr>
</table>

---

<a id="features"></a>
## 主要功能

- **纯 Rust 360° 3D 环绕机箱预览**
  - 原生 Direct2D 透视 3D 机箱舞台：支持 **360° 水平旋转** 与俯仰视角自由拖拽，右下角悬浮 HUD 提供 **自动环绕（Auto-Orbit）** 与 **重置视角**；跟随浅色 / 深色主题自动切换 **纯白海景房** 与 **曜石黑** 两套材质。
  - 在任意视角下直接点击机箱中的风扇、水冷头、灯带或显卡即可选中对应区域，不必对着「通道 1 / 通道 2」猜位置。
  - 开启 **「编辑机箱布局」** 后可直接拖拽组件还原真实装机位置，自由切换风扇位（顶部冷排、侧面/底部/前面板进风、后置排风）以及显卡横装 / 竖装。
  - 拖拽机箱边缘可自由调节长宽比，也提供 **紧凑机箱** / **标准中塔** / **宽体海景房** 三档快捷比例；收起预览、切到其他页面或处于常亮 / 熄灯状态时自动停止高频重绘。

- **14 种灯效 + 128 套锁齐相位的预设**
  - **14 种灯效**：
    - *基础*：纯色常亮、呼吸渐变、全彩循环、关闭灯光
    - *氛围*：极光丝绸、流光渐变、液态等离子、深空星尘
    - *动感*：彩虹波浪、霓虹脉冲、彗星追逐、赛博余烬
    - *联动*：**温控光谱**（随显卡温度或 CPU 负载变色）、**声波律动**（通过 Windows WASAPI 响应系统音频峰值）
  - **128 套内置预设**：含 **78 套整机 / 风扇 / 双区撞色方案** 与 **50 套显卡专属 RTX 方案**；点选显卡专属预设默认只改显卡灯条不动机箱风扇，也可以一键同步全机。自定义预设支持保存、**卡片内就地重命名**与删除。

- **色彩工作室、试看沙盒与一键还原**
  - 支持主色 / 副色 / 点缀色三段配色、2D HSB 拾色板、色相条、Hex 色值输入、12 个常用色块和实时波形条。
  - 默认启用 **Gamma 2.2 校正**（只作用于物理灯珠，不改变屏幕预览），避免低亮度下 ARGB 灯珠发白偏色。
  - 调色时不想让桌面跟着乱闪，可打开 **「仅试看预览」** 沙盒：所有修改只在 3D 机箱里模拟，满意再点 **「应用到设备」** 写入硬件，不满意直接 **「撤销还原」**。
  - 随时点击工具栏 **「还原默认」**，一键回到当前预设的原始配色和速度参数。

- **默认纯用户态、BIOS Q-Fan 只读曲线与一键可选 PawnIO**
  - 默认关闭 PawnIO（`pawnio_enabled = false`），全程只走 Windows 自带 `HidUsb.sys`、NVIDIA 官方 `nvapi64.dll` / `nvml.dll`、DXGI / AMD ADL2、WASAPI、只读 HWiNFO64 共享内存 / LHM WMI 与只读华硕 BIOS WMI（系统自带 `wmiacpi.sys`），**不安装也不加载任何 Ring-0 内核驱动**，兼容腾讯 ACE、Riot Vanguard、FACEIT、EAC、BattlEye。
  - 在支持的华硕主板上，**设备信息** 页免管理员即可自动展示 **只读 BIOS Q-Fan 风扇曲线**（各接口 PWM/DC/AUTO 模式、调速档位、温控源、最低转速限及 `20°C–100°C` Direct2D 温度-占空比曲线图，全程零写入，仅在启动和手动刷新时读取）；开启可选 PawnIO 后还会融合完整的 **10 点 Nuvoton `NCT6701D` SmartFan IV** 硬件曲线、准确识别华硕 `AIO_PUMP` 水泵接口与实时 PWM 占空比，并将已配置但停转的 `0 RPM` 接口收纳为紧凑空载栏。
  - 如果你不想常驻 HWiNFO64，又想直接查看 CPU 温度与主板/机箱风扇转速，在 **应用设置 → PawnIO** 打开开关（或点击 **自动安装 PawnIO**）即可：Aura Studio 会带 **实时下载进度条**（显示百分比、已下载大小与下载速度）自动下载官方签名版 `PawnIO_setup.exe` 及 `.bin` 模块（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`），自动校验 Authenticode 签名并经由标准 Windows UAC 确认完成安装。不用时，在设置里点 **卸载驱动** 即可一键清理干净。

- **顺手的原生桌面细节、自定义快捷键与字体排版**
  - **深色 / 浅色 / 跟随系统** 主题、**简体中文 / 繁體中文 / English / 日本語** 4 种界面语言（默认跟随 Windows 语言）、主屏工作区居中启动，以及侧边栏第 5 页 **独立「关于」页面**（集中展示核心特性、硬件兼容矩阵与 GitHub / Releases / Issues 快捷入口）。
  - 默认采用 **Segoe UI Variable + Noto Sans SC** 现代排版（优化 DirectWrite 中文 Medium 字重清晰度），提供 **5 套内置字体预设**、**`80%–135%` 连续全局字号滑块**与 4 档快捷比例（`92%` / `100%` / `108%` / `115%`）、可搜索的本机字体选择器，并支持导入本地 `.ttf` / `.otf` 字体文件。
  - **可自定义全局灯光开关快捷键**（默认 **`Ctrl + Alt + L`**）：在 **应用设置 → 常规** 点击按键盒即可直接录制新的组合键或 `F1–F24`，支持即时系统热键重绑定、冲突提示，并同步显示在托盘右键菜单与关于页。
  - 原生 Win32 系统托盘：支持关闭时隐藏到托盘、开机静默启动（`--minimized`）、托盘右键快捷切预设；休眠唤醒、USB 重连自动恢复灯光，Explorer 重启不丢托盘图标。

---

<a id="hardware"></a>
## 硬件与传感器支持

| 类别 | 支持范围 | 实现方式 |
| :--- | :--- | :--- |
| **主板 ARGB 控光** | **ASUS Aura USB HID 控制器**<br>实测：`TUF GAMING B850M-PLUS WIFI7`（`0B05:1BED`）。支持 Gen1–Gen5（`0x18F3`、`0x1939`、`0x19AF`、`0x1AA6`、`0x1BED`、`0x1B29`）、老款控制器（`0x1867`、`0x1872`、`0x18A3`、`0x18A5`、`0x1889`）及新款华硕主板启发式探测。 | 纯用户态 Win32 HID（`HidUsb.sys`），无需安装华硕 `LightingService` 或 Armoury Crate。 |
| **显卡 RGB 控光** | **NVIDIA RTX 显卡**：耕升 / 影驰 / 同德 `0x51` 与同德 / 耕升 `0x49` I2C 协议（实测耕升 RTX 5070 Ti `10B0:205C`）。 | 纯用户态动态加载 `nvapi64.dll` 走 100 kHz I2C；写入前强制核对 PCI ID 与只读 MCU 寄存器指纹，只写实时 RAM，绝不擦写显卡 Flash。 |
| **显卡实时遥测** | **NVIDIA**（温度、负载、功耗、显存、独立风扇转速与停转识别）<br>**AMD Radeon / Intel**（通过 DXGI 读取基础信息，AMD 通过 ADL2 读取温度、负载与转速） | 纯用户态 `nvml.dll`（免管理员权限），非 N 卡自动回退至 Windows DXGI + 动态 `atiadlxx.dll`。 |
| **CPU 温度与机箱风扇** | 主板 CPU 散热风扇、水泵、机箱风扇转速与 CPU 封装温度 | **默认（纯用户态）**：**HWiNFO64 共享内存**（`< 0.05 ms`，无反作弊冲突）或 **LibreHardwareMonitor / OpenHardwareMonitor WMI**。<br>**可选直读（设置 → PawnIO）**：打开开关即可带实时进度条自动下载、校验签名并安装官方签名 **PawnIO** 驱动（`PawnIO_setup.exe`）与 `.bin` 模块（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`），无需常驻 HWiNFO64，设置内支持一键 **卸载驱动**。 |
| **BIOS Q-Fan 曲线（只读）** | 支持的华硕主板（`CPU_FAN`、`CHA_FAN1–4`、`AIO_PUMP`、`W_PUMP+` 等） | 纯用户态只读 WMI（通过系统自带 `wmiacpi.sys` 免管理员查询 `root\wmi\ASUSManagement`，零写入）；开启 PawnIO 后自动融合完整 10 点 Nuvoton `NCT6701D` SuperIO SmartFan IV 硬件曲线、精确水泵映射与实时 PWM 占空比。 |
| **无硬件体验** | 任意 64 位 Windows 10 / 11 电脑 | 内置 **虚拟演示模式**（3 路虚拟主板 ARGB + 1 张虚拟 RTX 5070 Ti），无兼容硬件时自动进入，也可在设置中手动开关。 |

---

<a id="quickstart"></a>
## 安装与使用

### 方式 A：直接下载预编译版本（推荐）

无需安装 Rust 环境，直接前往 [**GitHub Releases**](https://github.com/Awoodwhale/aura-studio/releases/latest) 下载：

- **单文件便携版（`aura-studio-v1.2.0-windows-x64.exe`）**：下载后双击即可运行。
- **完整压缩包（`aura-studio-v1.2.0-windows-x64.zip`）**：包含主程序、文档、安装脚本与华硕服务切换脚本。解压后可直接运行 `aura-studio.exe`，或运行安装脚本部署到 `%LOCALAPPDATA%\Programs\AuraStudio` 并创建「开始菜单」快捷方式：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

> 发布页附带 `SHA256SUMS.txt`，可在 PowerShell 用 `Get-FileHash .\aura-studio-v1.2.0-windows-x64.exe -Algorithm SHA256` 校验文件哈希。

### 方式 B：从源码编译

环境要求：64 位 Windows 10 / 11、Rust 工具链（`rustup`，支持 Rust 2024 edition）、Visual Studio C++ Build Tools（MSVC）。

```powershell
# 1. 运行单元测试（无需真实灯控硬件）
cargo test --lib

# 2. 编译 Release 正式版（生成 target\release\aura-studio.exe）
cargo build --release

# 3. 安装到 %LOCALAPPDATA%\Programs\AuraStudio 并刷新开始菜单快捷方式
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1

# 安装后直接打开主窗口
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

静默启动到系统托盘（不弹出主窗口，适合开机自启）：

```powershell
& "$env:LOCALAPPDATA\Programs\AuraStudio\aura-studio.exe" --minimized
```

> **为什么建议装到 `%LOCALAPPDATA%\Programs\AuraStudio`？**
> 直接在仓库 `target\release\` 下运行，清理构建目录会让快捷方式和开机自启失效；部分受限工作目录里编译出来的可执行文件还可能继承 Low Integrity 权限，导致无法读取 `Global\HWiNFO_SENS_SM2`。`install_aura_studio.ps1` 会把新版程序复制到标准 Medium Integrity 目录并更新开始菜单快捷方式。

### 开启 CPU 温度与机箱/散热风扇读数

#### 方式 1：纯用户态读取（默认，反作弊安全）

- **HWiNFO64（推荐）**：
  1. 启动 **HWiNFO64**，勾选 **「仅传感器（Sensors-only）」**；
  2. 在 HWiNFO64 设置中打开 **「共享内存支持（Shared Memory Support）」**（免费版和 Pro 版都支持）；
  3. 回到 Aura Studio 的 **「设备信息」** 页点击 **「刷新设备」**（耗时 `< 0.05 ms`，Aura Studio 本身不加载任何内核驱动）。
- **LibreHardwareMonitor / OpenHardwareMonitor**：
  - 保持后台运行，回到 Aura Studio **「设备信息」** 页点 **「刷新设备」**，程序会自动通过 WMI 读取温度和转速。

#### 方式 2：可选 PawnIO 直读（默认关闭，开启即自动安装）

如果你想直接读取 CPU 温度与主板/散热器风扇转速，不想同时开着 HWiNFO64，无需手动找安装包：

1. 打开 Aura Studio 的 **「应用设置 → PawnIO」** 开启开关（或在设置 /「设备信息」风扇卡片中点击 **「自动安装 PawnIO」**）。
2. 如果本机尚未安装驱动或模块，Aura Studio 会从官方 GitHub 发布页自动下载签名版 `PawnIO_setup.exe`（`namazso/PawnIO.Setup`），并在界面实时显示下载进度条、MB 进度与速度；随后校验文件头与 Windows Authenticode 数字签名，在您通过 Windows UAC 确认后完成安装，并自动下载部署官方签名 `.bin` 模块（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`，来自 `namazso/PawnIO.Modules`）到 `%APPDATA%\AuraStudio\pawnio\modules\`。
3. 安装完成后会自动立即连接并显示 CPU 温度与主板/机箱风扇转速（若暂不可用会自动回退到 HWiNFO64 / WMI）。
4. 随时可将开关关闭以立刻释放驱动句柄并回到纯用户态，或在 **应用设置** 里点击 **「卸载驱动」** 一键彻底移除 PawnIO。

> **反作弊提示：** PawnIO **默认关闭**（`pawnio_enabled = false`），Aura Studio 本体不内置任何 `.sys` 驱动。关闭状态下不会下载任何文件、不会安装驱动、不会加载 `PawnIOLib.dll`，也绝不访问 `\\.\PawnIO`。虽然 PawnIO 是官方签名、按模块受限执行的驱动（不同于 `WinRing0`），但它依然运行在内核态；如果您常玩带严格反作弊的游戏（腾讯 ACE、Riot Vanguard、FACEIT、EAC、BattlEye），建议保持关闭（或点击 **卸载驱动** 一键移除）。

---

<a id="faq"></a>
## 常见问题 FAQ

<details>
<summary><strong>1. 为什么默认不直接读取 CPU 温度和主板风扇转速？</strong></summary>
<br />

Windows 不允许普通用户态程序直接读写主板上的 SuperIO 传感器芯片（如 Nuvoton NCT679x / NCT6687D）和 CPU MSR 寄存器。想直接读就必须经过 Ring-0 内核驱动，而很多网游反作弊会拦截或警告这类驱动。

因此 Aura Studio **默认保持纯用户态**（`pawnio_enabled = false`），通过 HWiNFO64 共享内存或 LibreHardwareMonitor WMI 读取；如果您不想多开监控软件，直接打开 **应用设置 → PawnIO** 开关，程序会自动下载、验签并安装官方签名 PawnIO 驱动与模块，不用时还能在设置里一键 **卸载驱动**。

另外：如果多把机箱风扇插在普通 1 分 3 无源 PWM 分线器上，因为只有主风扇接通了 Pin 3 测速针脚，主板接口物理上原本就只能读出 1 个转速。

</details>

<details>
<summary><strong>2. HWiNFO64、LibreHardwareMonitor 和可选 PawnIO 该怎么选？</strong></summary>
<br />

- **玩带严格反作弊的网游（ACE / Vanguard / FACEIT / EAC / BattlEye）**：保持 PawnIO 关闭，配合 **HWiNFO64 共享内存** 使用（延迟 `< 0.05 ms`）。
- **平时已经开着 LibreHardwareMonitor / OpenHardwareMonitor**：保持 PawnIO 关闭，Aura Studio 会自动通过 WMI 读取。
- **不想后台多开监控软件、希望直读 CPU 温度和机箱风扇**：直接在 **应用设置 → PawnIO** 打开开关，程序会自动下载、校验签名并经由 UAC 安装官方驱动与 `.bin` 模块，随时可一键 **卸载驱动**。

</details>

<details>
<summary><strong>3. 灯光闪烁或和华硕 Armoury Crate / Aura Sync 抢控制权怎么办？</strong></summary>
<br />

装过华硕奥创（Armoury Crate）或 Aura Sync 的机器上，后台服务 `LightingService` 会和 Aura Studio 同时向同一个 USB HID 控制器发包，导致灯光闪烁。

- **临时停止**：Aura Studio 检测到冲突会在顶部显示提示条，点 **「停止 LightingService」** 即可（或在「应用设置 → 硬件诊断」里操作；停止系统服务需要管理员权限）。
- **彻底停用且 100% 可逆（推荐）**：以**管理员身份**运行 PowerShell 执行自带脚本。脚本不会卸载任何华硕软件，修改前会自动把原始服务状态备份到 `%APPDATA%\AuraStudio\asus_switch_backup.json`：

```powershell
# 查看当前华硕服务状态（只读，无需管理员）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1

# 仅停用灯控冲突服务（LightingService 与 GameSDK Service）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# 停用全部华硕后台服务与计划任务（不影响 BIOS Q-Fan；加 -KeepFanControl 可保留华硕风扇服务）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# 一键恢复全部华硕服务与计划任务到原本状态
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

</details>

<details>
<summary><strong>4. 配置文件存在哪里？重装系统怎么备份？</strong></summary>
<br />

所有配置（灯效参数、自定义预设、3D 机箱比例与布局、灯珠数量、主题、字体与字号缩放、自定义全局快捷键、语言和 `pawnio_enabled` 开关）都存在这一个 JSON 文件里：

```text
%APPDATA%\AuraStudio\config.json
```

换机或重装系统时备份并还原这个文件即可。

</details>

<details>
<summary><strong>5. 没有华硕主板或支持的 RTX 显卡也能试试吗？</strong></summary>
<br />

可以。内置的 **虚拟演示模式** 提供 3 路虚拟主板 ARGB 分区和 1 张虚拟 RTX 5070 Ti。没检测到兼容硬件时会自动开启，也可以在 **「应用设置 → 渲染与性能」** 里手动切换。

</details>

---

<a id="dev"></a>
## 架构与工程文档

### 系统架构概览

```mermaid
flowchart LR
    subgraph UI["原生桌面层 (Windows User-Mode)"]
        NSH["NSH Direct2D UI (3D 环绕机箱与 5 页面)"]
        TRAY["Win32 系统托盘 + 全局快捷键"]
    end

    subgraph CORE["状态与灯光核心"]
        STORE["AppStore Signals (实时同步与试看沙盒)"]
        ENGINE["AuraEngine (30 FPS / Gamma 2.2 / 128 预设)"]
    end

    subgraph HAL["硬件抽象层 (用户态 HAL)"]
        ASUS["ASUS Aura USB HID (HidUsb.sys)"]
        NVAPI["NVIDIA NVAPI I2C (nvapi64.dll)"]
        DEMO["Virtual Demo 虚拟控制器"]
    end

    subgraph TELEM["传感器遥测 (默认用户态 + 可选 PawnIO)"]
        GPU["NVML / DXGI / ADL2 (显卡温度与转速)"]
        AUDIO["WASAPI 音频峰值 (声波律动)"]
        SENS["HWiNFO64 SM2 / LHM WMI (默认)"]
        PAWN["可选 PawnIO (默认关闭，开启自动安装)"]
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
    PAWN -.->|"仅 pawnio_enabled = true"| ENGINE
    ENGINE -.->|"1 Hz 状态与遥测快照"| STORE
```

### 工程文档索引

以下工程文档统一以英文编写，并与 Rust 源码逐项核对：

| 文档 | 内容说明 |
| :--- | :--- |
| **[docs/README.md](docs/README.md)** | 工程文档总索引、阅读路线与维护规范 |
| **[docs/architecture.md](docs/architecture.md)** | 系统分层架构、线程模型、锁顺序与启动/退出生命周期 |
| **[docs/ui-design.md](docs/ui-design.md)** | 深/浅色设计 Token、Direct2D 渲染性能规则与 3D 机箱投影算法 |
| **[docs/frontend-backend-protocol.md](docs/frontend-backend-protocol.md)** | 前后端交互时序、`AppStore` 信号清单与 `config.json` Schema |
| **[docs/hardware-protocols.md](docs/hardware-protocols.md)** | ASUS HID / NVAPI I2C 协议细节、用户态遥测、可选 PawnIO ABI 与反作弊说明 |
| **[AGENTS.md](AGENTS.md)** | 开发者与 AI Agent 协作手册、硬件安全红线与编译验证流程 |

### 目录结构

```text
aura-studio/
├── assets/
│   ├── icon.ico                     # 程序与托盘图标（编译期嵌入 Win32 Resource ID 1）
│   └── logo.png                     # 标题栏与关于页图标（256×256 PNG）
├── docs/
│   ├── README.md                    # 工程文档索引（英文）
│   ├── architecture.md              # 系统架构与线程并发模型
│   ├── ui-design.md                 # 界面设计规范与 3D 机箱渲染规格
│   ├── frontend-backend-protocol.md # 前后端状态与交互协议
│   ├── hardware-protocols.md        # 硬件协议、传感器遥测与可选 PawnIO
│   ├── assets/
│   │   └── hero-banner.jpg          # 头部硬件展示图
│   └── screenshots/                 # 原生界面截图（深/浅色编辑页、预设、设备、设置）
├── scripts/
│   ├── install_aura_studio.ps1      # 安装到 %LOCALAPPDATA%\Programs\AuraStudio 并创建开始菜单快捷方式
│   └── switch_from_asus.ps1         # 100% 可逆的华硕服务与计划任务切换脚本
├── src/
│   ├── main.rs                      # Windows GUI 入口（无控制台黑框）
│   ├── lib.rs                       # 应用根组件、托盘分发、可自定义全局快捷键、主屏居中窗口、单实例唤醒
│   ├── store.rs                     # 响应式 AppStore（26 信号）、试看沙盒、预设还原/重命名、连续字号、异步刷新
│   ├── i18n.rs                      # 4 种界面语言词库（EN / 简中 / 繁中 / 日语）与系统语言检测
│   ├── tray_win32.rs                # 独立 Win32 托盘线程、动态快捷键菜单、预设菜单、休眠唤醒与 USB 重连监听
│   ├── hal/                         # ASUS Aura USB HID、NVIDIA NVAPI I2C、虚拟演示控制器
│   ├── engine/                      # 30 FPS 灯光引擎、14 种灯效、Gamma 2.2 LUT、128 套预设、冲突防护
│   ├── telemetry/                   # NVML/ADL2/DXGI、CPU/内存、HWiNFO64 SM2、LHM WMI、华硕 BIOS Q-Fan WMI、WASAPI、可选 PawnIO（含 10 点 SmartFan IV）
│   └── ui/                          # 无边框标题栏、可收缩侧边栏、纯 Rust 3D 环绕机箱（preview + preview_3d）与 5 个主页面（含独立关于页）
├── build.rs                         # 嵌入 Windows 图标与 PE 版本信息
├── Cargo.toml                       # Rust 2024 项目清单
├── LICENSE                          # MIT + NO CLAUDE 许可协议（MITNC-1.0）
├── README.md                        # 英文主 README
├── README.zh-CN.md                  # 简体中文 README
├── README.zh-TW.md                  # 繁体中文 README
├── README.ja.md                     # 日文 README
├── AGENTS.md                        # 开发者与 AI Agent 工程手册
└── CLAUDE.md                        # AI 工具入口指针（@AGENTS.md）
```

---

## 许可协议

Aura Studio 采用 **[MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)**（`LicenseRef-MITNC-1.0`）协议发布，完整条款见 [`LICENSE`](LICENSE)。

---

<div align="center">
  <sub>Built with <strong>Rust + Direct2D</strong> · 默认纯用户态 · 按需可选官方签名 PawnIO · MITNC-1.0</sub>
</div>
