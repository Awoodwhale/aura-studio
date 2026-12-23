<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · **[繁體中文](README.zh-TW.md)** · [日本語](README.ja.md)

<br />

<img src="assets/logo.png" alt="Aura Studio Logo" width="112" />

<h1>Aura Studio</h1>

<p>
  <strong>輕量、原生的 Windows ARGB 燈光控制台，預設純使用者模式執行</strong><br />
  以 Rust + Direct2D 開發，不包 Electron，不捆綁核心驅動程式，預設不與遊戲防作弊衝突
</p>

<p>
  <a href="https://github.com/Awoodwhale/aura-studio/releases/latest"><img src="https://img.shields.io/github/v/release/Awoodwhale/aura-studio?style=flat-square&color=06B6D4&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-2024_Edition-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-10_%2F_11_x64-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/UI-Direct2D_Native-06B6D4?style=flat-square" alt="Direct2D Native" />
  <img src="https://img.shields.io/badge/Default-Pure_User--Mode-10B981?style=flat-square" alt="預設純使用者模式" />
  <img src="https://img.shields.io/badge/Anti--Cheat-Safe_by_Default-22C55E?style=flat-square" alt="預設相容防作弊" />
  <img src="https://img.shields.io/badge/Presets-128_Built--in-8B5CF6?style=flat-square" alt="128 組內建預設" />
  <img src="https://img.shields.io/badge/UI_Languages-4-EC4899?style=flat-square" alt="4 種介面語言" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MITNC--1.0-6366F1?style=flat-square" alt="MITNC-1.0 授權" /></a>
</p>

<p>
  <a href="#why">為什麼用它</a> ·
  <a href="#screenshots">介面截圖</a> ·
  <a href="#features">主要功能</a> ·
  <a href="#hardware">硬體與感測器</a> ·
  <a href="#quickstart">安裝與設定</a> ·
  <a href="#faq">常見問題</a> ·
  <a href="#dev">架構與文件</a>
</p>

<br />

<img src="docs/assets/hero-banner.jpg" alt="Aura Studio — 6 顆 ARGB 風扇與 RTX 顯示卡同步蒸汽波日落燈效" width="100%" />

<sub><em>海景房 6 顆 ARGB 風扇與 RTX 顯示卡同步執行「蒸汽波日落」燈效。</em></sub>

<br /><br />

<img src="docs/screenshots/studio-dark.png" alt="Aura Studio 深色模式 — 燈光編輯頁" width="100%" />

<sub><em>原生 Direct2D 桌面介面（深色模式）：360° 3D 環繞機殼預覽與 14 種燈效模式。</em></sub>

</div>

---

<a id="why"></a>
## 為什麼要做 Aura Studio？

只是想把機殼燈光調順眼，但主機板與顯示卡的官方燈控軟體動輒數百 MB，背景常駐七八個服務與排程工作，還常夾帶 Ring-0 核心驅動程式跟遊戲防作弊起衝突，結果連風扇與顯示卡的呼吸節拍都對不齊。

**Aura Studio** 是一個單一執行檔的 **Rust + Direct2D** 原生桌面程式。不依賴 Electron 或 WebView2，不捆綁任何 `.sys` 核心驅動程式，縮小至系統匣後幾乎不佔用 CPU 與顯示卡資源。

| 比較項目 | 常見主機板 / 顯示卡官方燈控 | Aura Studio |
| :--- | :--- | :--- |
| **體積與背景負載** | 數百 MB 至數 GB，常駐 7–10 個服務、遙測與排程工作 | **單一執行檔獨立運作**，縮到系統匣即自動暫停介面重繪與遙測輪詢 |
| **核心驅動與防作弊** | 常見內建 `WinRing0` / `AsIO3` 等 Ring-0 驅動，容易被防作弊阻擋或藍屏 | **預設 100% 純使用者模式**（`pawnio_enabled = false`），不載入核心驅動，相容 ACE / Vanguard / FACEIT / EAC / BattlEye |
| **介面框架與反應速度** | 多為 WebView / Electron 封裝，開啟慢、吃記憶體、調色易卡頓 | **原生 Rust + Direct2D**，即開即用；收起預覽或切換頁面即停止畫布重繪 |
| **多裝置節拍同步** | 主機板風扇與顯示卡各自計時，呼吸與脈衝相位容易錯開 | **統一 30 FPS 時脈基準**，128 組內建預設出廠對齊風扇與顯示卡相位 |
| **調光操作體驗** | 對著「通道 1 / 通道 2」盲調，改亂後難以回復 | **360° 3D 環繞機殼直點** + **僅試看預覽沙盒** + **一鍵還原預設值** |
| **跨硬體整合** | 主機板與顯示卡各自安裝軟體，服務互相搶控造成燈珠閃爍 | **同一介面管理華碩主機板 ARGB 與支援的 NVIDIA RTX 顯示卡**，內建無硬體展示模式 |

---

<a id="screenshots"></a>
## 介面截圖

### 深色 / 淺色雙主題（燈光編輯）

採用主螢幕置中開啟的 Windows 11 原生無邊框視窗（`40pt` 標題列），支援 **深色 / 淺色 / 跟隨系統** 即時切換，左側導覽列可收合為 `64px` 圖示條。純 Rust 3D 環繞機殼會依主題自動切換質感：**深色模式呈現曜石黑裝機，淺色模式切換為雪白海景房裝機**。

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-dark.png" alt="Aura Studio 深色模式 — 燈光編輯" width="100%" /><br />
      <sub><strong>深色模式（Dark）</strong> · 低眩光夜間介面，曜石黑 3D 環繞機殼預覽與 14 種燈效模式</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-light.png" alt="Aura Studio 淺色模式 — 燈光編輯" width="100%" /><br />
      <sub><strong>淺色模式（Light）</strong> · 清晰高對比淺色介面，雪白海景房 3D 機殼預覽</sub>
    </td>
  </tr>
</table>

### 預設畫廊（128 組內建方案 & 調光指南）

內建 **128 組** 預設方案，包含 **78 組整機 / 風扇 / 雙區撞色方案** 與 **50 組顯示卡專屬 RTX 方案**（涵蓋 7 大分類），並附有 **「調光指南」**（8 組實測搭配與 5 條參數建議）。所有呼吸、脈衝、彗星、星塵、聲波類預設出廠均鎖齊相位，自訂預設支援 **卡片內即時重新命名**。

<div align="center">
  <img src="docs/screenshots/presets.png" alt="Aura Studio 預設畫廊" width="100%" /><br />
  <sub><strong>預設頁面</strong> · 色票即時預覽、分類篩選、顯示卡獨立套用與自訂預設儲存 / 即時重新命名</sub>
</div>

### 裝置遙測、水冷泵速與 BIOS 調速曲線

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices.png" alt="Aura Studio 裝置資訊與即時散熱" width="100%" /><br />
      <sub><strong>裝置資訊與即時散熱</strong> · 免系統管理員讀取 RTX 顯示卡遙測、<code>AIO_PUMP</code> 水冷泵速與機殼風扇 RPM/PWM 佔空比，以及閒置介面狀態</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices-curves.png" alt="Aura Studio 唯讀 BIOS 風扇調速曲線" width="100%" /><br />
      <sub><strong>唯讀 BIOS 調速曲線</strong> · 完整 10 點 Nuvoton SmartFan IV 與華碩 BIOS Q-Fan <code>20°C–100°C</code> 溫控曲線及即時 CPU 溫度標線</sub>
    </td>
  </tr>
</table>

### 字體排版、設定與獨立關於頁

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings.png" alt="Aura Studio 字體排版與應用程式設定" width="100%" /><br />
      <sub><strong>一般偏好與字體排版</strong> · 主題與 4 種語言、可自訂全域快速鍵錄製器、5 套精選字體、<code>80%–135%</code> 連續字級滑桿與本機字體匯入</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings-about.png" alt="Aura Studio 獨立關於應用頁" width="100%" /><br />
      <sub><strong>獨立「關於應用」頁</strong> · 側邊欄第 5 頁開源展示，包含版本與遙測狀態徽章、GitHub / 發行版本 / 問題回報捷徑、6 項核心能力卡片與硬體相容矩陣</sub>
    </td>
  </tr>
</table>

---

<a id="features"></a>
## 主要功能

- **純 Rust 360° 3D 環繞機殼預覽**
  - 原生 Direct2D 透視 3D 機殼舞台：支援 **360° 水平環繞** 與俯仰角度自由拖曳，右下角懸浮 HUD 提供 **自動旋轉（Auto-Orbit）** 與 **重設視角**；隨淺色 / 深色主題自動切換 **雪白海景房** 與 **曜石黑** 兩組材質。
  - 在任何角度下直接點選機殼中的風扇、水冷頭、燈條或顯示卡即可編輯該區域，不用靠「通道 1 / 通道 2」猜位置。
  - 開啟 **「編輯機殼配置」** 後可直接拖曳零件還原實際裝機擺位，自由切換風扇安裝位（頂部冷排、側面/底部/前面板進風、後置排風）與顯示卡橫裝 / 直立。
  - 拖曳機殼邊緣可自由調整長寬比例，亦提供 **緊湊機殼** / **標準中塔** / **寬體海景房** 三組快捷比例；收起預覽、切換分頁或處於恆亮 / 關燈模式時自動停止高頻重繪。

- **14 種燈效 + 128 組鎖齊相位的預設**
  - **14 種燈效**：
    - *基礎*：單色恆亮、呼吸漸變、全彩循環、關閉燈光
    - *氛圍*：極光絲綢、流光漸層、液態電漿、深空星塵
    - *動感*：彩虹波浪、霓虹脈衝、彗星追逐、賽博餘燼
    - *聯動*：**溫控光譜**（依顯示卡溫度或 CPU 負載變色）、**聲波律動**（透過 Windows WASAPI 追蹤系統音訊峰值）
  - **128 組內建預設**：包含 **78 組整機 / 風扇 / 雙區撞色方案** 與 **50 組顯示卡專屬 RTX 方案**；套用顯示卡專屬預設時預設只改顯示卡燈條，不動機殼風扇，也能一鍵同步整機。自訂預設支援儲存、**卡片內即時重新命名**與刪除。

- **色彩工作室、試看沙盒與一鍵還原**
  - 支援主色 / 副色 / 點綴色三段配色、2D HSB 拾色盤、色相條、Hex 色碼輸入、12 組常用色票與即時波形條。
  - 預設啟用 **Gamma 2.2 校正**（僅套用於實體燈珠，不影響螢幕預覽），改善低亮度下 ARGB 燈珠發白偏色的問題。
  - 調色時不想讓實體燈光跟著閃動，可開啟 **「僅試看預覽」** 沙盒：所有變更僅在 3D 機殼中預覽，滿意後再按 **「套用至裝置」** 寫入硬體，不滿意可直接 **「捨棄還原」**。
  - 隨時點選工具列 **「還原預設」**，一鍵回復目前預設方案的原始配色與速度。

- **預設純使用者模式、BIOS Q-Fan 唯讀曲線與一鍵選用 PawnIO**
  - 預設關閉 PawnIO（`pawnio_enabled = false`），全程僅使用 Windows 內建 `HidUsb.sys`、NVIDIA 官方 `nvapi64.dll` / `nvml.dll`、DXGI / AMD ADL2、WASAPI、唯讀 HWiNFO64 共享記憶體 / LHM WMI 與唯讀華碩 BIOS WMI（系統內建 `wmiacpi.sys`），**不安裝也不載入任何 Ring-0 核心驅動程式**，相容 Tencent ACE、Riot Vanguard、FACEIT、EAC 與 BattlEye。
  - 在支援的華碩主機板上，**裝置資訊** 頁面免系統管理員即可呈現 **唯讀 BIOS Q-Fan 風扇曲線**（各接頭 PWM/DC/AUTO 模式、調速設定檔、溫控來源、最低轉速下限與 `20°C–100°C` Direct2D 溫度-占空比曲線圖，全程零寫入，僅於啟動與手動重新整理時讀取）；開啟可選 PawnIO 後會自動整合完整的 **10 點 Nuvoton `NCT6701D` SmartFan IV** 硬體曲線、準確對應華碩 `AIO_PUMP` 水冷幫浦與即時 PWM 占空比，並把已設定但目前為 `0 RPM` 的接頭整理至精簡閒置列。
  - 若不想背景常駐 HWiNFO64，又希望直接檢視 CPU 溫度與主機板/機殼風扇轉速，在 **應用程式設定 → PawnIO** 開啟開關（或點擊 **自動安裝 PawnIO**）即可：Aura Studio 會以 **即時下載進度條**（顯示百分比、MB 進度與下載速度）自動下載官方簽章 `PawnIO_setup.exe` 及 `.bin` 感測模組（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`），自動驗證 Authenticode 簽章並經由標準 Windows UAC 確認完成安裝。設定內也提供一鍵 **解除安裝驅動** 按鈕，隨時可乾淨移除。

- **順手的原生桌面細節、自訂快速鍵與字型排版**
  - **深色 / 淺色 / 跟隨系統** 主題、**繁體中文 / 简体中文 / English / 日本語** 4 種介面語言（預設跟隨 Windows 語言）、主螢幕工作區置中啟動，以及側邊欄第 5 頁 **獨立「關於」頁面**（集中呈現核心特色、硬體相容矩陣與 GitHub / Releases / Issues 快捷入口）。
  - 預設採用 **Segoe UI Variable + Noto Sans SC** 現代排版（修正 DirectWrite 中文字重過粗問題），內建 **5 組精選字型預設**、**`80%–135%` 連續全域字級滑桿**與 4 組快捷比例（`92%` / `100%` / `108%` / `115%`）、可搜尋系統字型選擇器，並支援匯入本機 `.ttf` / `.otf` 字型檔。
  - **可自訂全域燈光開關快速鍵**（預設 **`Ctrl + Alt + L`**）：於 **應用程式設定 → 一般** 點擊錄製框即可即時綁定新組合鍵或 `F1–F24`，支援系統快速鍵衝突偵測，並同步顯示於系統匣選單與關於頁面。
  - 原生 Win32 系統匣：支援關閉視窗時縮小至系統匣、開機靜默啟動（`--minimized`）、右鍵快速切換預設；休眠喚醒與 USB 重新連線後自動恢復燈光，Explorer 重啟也不會遺失圖示。

---

<a id="hardware"></a>
## 硬體與感測器支援

| 類別 | 支援範圍 | 實作方式 |
| :--- | :--- | :--- |
| **主機板 ARGB 控光** | **ASUS Aura USB HID 控制器**<br>實測：`TUF GAMING B850M-PLUS WIFI7`（`0B05:1BED`）。支援 Gen1–Gen5（`0x18F3`、`0x1939`、`0x19AF`、`0x1AA6`、`0x1BED`、`0x1B29`）、舊款控制器（`0x1867`、`0x1872`、`0x18A3`、`0x18A5`、`0x1889`）及新款華碩主機板啟發式偵測。 | 純使用者模式 Win32 HID（`HidUsb.sys`），無需安裝華碩 `LightingService` 或 Armoury Crate。 |
| **顯示卡 RGB 控光** | **NVIDIA RTX 顯示卡**：耕升 / 影馳 / 同德 `0x51` 與同德 / 耕升 `0x49` I2C 協定（實測耕升 RTX 5070 Ti `10B0:205C`）。 | 純使用者模式動態載入 `nvapi64.dll` 走 100 kHz I2C；寫入前嚴格比對 PCI ID 與唯讀 MCU 暫存器指紋，僅寫入即時 RAM，絕不抹寫顯示卡 Flash。 |
| **顯示卡即時遙測** | **NVIDIA**（溫度、負載、功耗、VRAM、獨立風扇轉速與停轉辨識）<br>**AMD Radeon / Intel**（透過 DXGI 讀取基本資訊，AMD 透過 ADL2 讀取溫度、負載與轉速） | 純使用者模式 `nvml.dll`（免系統管理員權限），非 NVIDIA 卡自動回退至 Windows DXGI + 動態 `atiadlxx.dll`。 |
| **CPU 溫度與機殼風扇** | 主機板 CPU 風扇、水冷幫浦、機殼風扇轉速與 CPU 封裝溫度 | **預設（純使用者模式）**：**HWiNFO64 共享記憶體**（`< 0.05 ms`，無防作弊衝突）或 **LibreHardwareMonitor / OpenHardwareMonitor WMI**。<br>**可選直讀（設定 → PawnIO）**：開啟開關即可附帶即時進度條自動下載、驗證簽章並安裝官方簽章 **PawnIO** 驅動（`PawnIO_setup.exe`）與 `.bin` 模組（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`），無需執行 HWiNFO64，設定頁支援一鍵 **解除安裝驅動**。 |
| **BIOS Q-Fan 曲線（唯讀）** | 支援的華碩主機板（`CPU_FAN`、`CHA_FAN1–4`、`AIO_PUMP`、`W_PUMP+` 等） | 純使用者模式唯讀 WMI（透過系統內建 `wmiacpi.sys` 免管理員查詢 `root\wmi\ASUSManagement`，零寫入）；啟用 PawnIO 時自動融合完整 10 點 Nuvoton `NCT6701D` SuperIO SmartFan IV 硬體曲線、準確幫浦對應與即時 PWM 占空比。 |
| **無硬體體驗** | 任意 64 位元 Windows 10 / 11 電腦 | 內建 **虛擬展示模式**（3 組虛擬主機板 ARGB + 1 張虛擬 RTX 5070 Ti），未偵測到相容硬體時自動啟用，也可在設定中手動切換。 |

---

<a id="quickstart"></a>
## 安裝與設定

### 方式 A：直接下載預編譯版本（推薦）

不需安裝 Rust 工具鏈，直接前往 [**GitHub Releases**](https://github.com/Awoodwhale/aura-studio/releases/latest) 下載：

- **單一可攜執行檔（`aura-studio-v1.2.0-windows-x64.exe`）**：下載後雙擊即可執行。
- **完整壓縮包（`aura-studio-v1.2.0-windows-x64.zip`）**：內含主程式、說明文件、本機安裝腳本與華碩服務切換腳本。解壓後可直接執行 `aura-studio.exe`，或執行安裝腳本安裝到 `%LOCALAPPDATA%\Programs\AuraStudio` 並建立「開始功能表」捷徑：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

> 發布頁面附有 `SHA256SUMS.txt`，可在 PowerShell 使用 `Get-FileHash .\aura-studio-v1.2.0-windows-x64.exe -Algorithm SHA256` 驗證雜湊值。

### 方式 B：從原始碼編譯

環境需求：64 位元 Windows 10 / 11、Rust 工具鏈（`rustup`，支援 Rust 2024 edition）、Visual Studio C++ Build Tools（MSVC）。

```powershell
# 1. 執行單元測試（不需要實體燈控硬體）
cargo test --lib

# 2. 編譯 Release 正式版（產出 target\release\aura-studio.exe）
cargo build --release

# 3. 安裝至 %LOCALAPPDATA%\Programs\AuraStudio 並更新開始功能表捷徑
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1

# 安裝後直接啟動主視窗
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

靜默啟動至系統匣（不顯示主視窗，適合開機自動啟動）：

```powershell
& "$env:LOCALAPPDATA\Programs\AuraStudio\aura-studio.exe" --minimized
```

> **為什麼建議安裝到 `%LOCALAPPDATA%\Programs\AuraStudio`？**
> 直接從專案 `target\release\` 執行，清除建置目錄會導致捷徑與開機自啟失效；在受限工作目錄中建置的執行檔也可能繼承 Low Integrity 權限，無法讀取 `Global\HWiNFO_SENS_SM2`。`install_aura_studio.ps1` 會複製一份標準 Medium Integrity 執行檔到使用者程式目錄並更新捷徑。

### 開啟 CPU 溫度與機殼/散熱器風扇讀數

#### 方式 1：純使用者模式讀取（預設，相容防作弊）

- **HWiNFO64（推薦）**：
  1. 啟動 **HWiNFO64**，勾選 **「僅感測器（Sensors-only）」**；
  2. 在 HWiNFO64 設定中開啟 **「共享記憶體支援（Shared Memory Support）」**（免費版與 Pro 版皆支援）；
  3. 回到 Aura Studio 的 **「裝置資訊」** 頁面點選 **「重新整理裝置」**（讀取耗時 `< 0.05 ms`，Aura Studio 本身不載入核心驅動）。
- **LibreHardwareMonitor / OpenHardwareMonitor**：
  - 保持於背景執行，回到 Aura Studio **「裝置資訊」** 頁面點選 **「重新整理裝置」**，程式會自動透過 WMI 讀取溫度與轉速。

#### 方式 2：可選 PawnIO 直讀（預設關閉，開啟即自動安裝）

若希望在不開啟 HWiNFO64 的情況下直接讀取 CPU 溫度與主機板/機殼風扇轉速，無需手動找檔案下載：

1. 開啟 Aura Studio 的 **「應用程式設定 → PawnIO」** 開啟開關（或在設定 /「裝置資訊」風扇卡片點擊 **「自動安裝 PawnIO」**）。
2. 若本機尚未安裝驅動或模組，Aura Studio 會從官方 GitHub 發布頁自動下載簽章版 `PawnIO_setup.exe`（`namazso/PawnIO.Setup`），並於介面即時顯示下載進度條、MB 進度與速度；隨後驗證檔案標頭與 Windows Authenticode 簽章，在您透過 Windows UAC 確認後完成安裝，並自動下載部署官方簽章 `.bin` 模組（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`，來自 `namazso/PawnIO.Modules`）至 `%APPDATA%\AuraStudio\pawnio\modules\`。
3. 安裝完成後即刻連線並顯示 CPU 溫度與主機板/機殼風扇轉速（若暫時無法讀取會自動回退至 HWiNFO64 / WMI）。
4. 隨時可關閉開關以立即釋放控制代碼並回到純使用者模式，或於 **應用程式設定** 點選 **「解除安裝驅動」** 一鍵乾淨移除 PawnIO。

> **防作弊提醒：** PawnIO **預設關閉**（`pawnio_enabled = false`），Aura Studio 本身不含任何 `.sys` 核心驅動程式。關閉時不會下載任何檔案、不會安裝驅動、不會載入 `PawnIOLib.dll`，也絕不存取 `\\.\PawnIO`。雖然 PawnIO 是官方簽章、受模組限制的驅動（不同於 `WinRing0`），但本質上仍屬核心驅動程式；如果您遊玩採用嚴格防作弊系統的遊戲（Tencent ACE、Riot Vanguard、FACEIT、EAC、BattlEye），建議維持關閉（或點選 **解除安裝驅動** 一鍵移除）。

---

<a id="faq"></a>
## 常見問題 FAQ

<details>
<summary><strong>1. 為什麼預設不直接讀取 CPU 溫度與主機板風扇轉速？</strong></summary>
<br />

Windows 預設禁止一般使用者模式程式直接讀寫主機板 SuperIO 感測晶片（如 Nuvoton NCT679x / NCT6687D）與 CPU MSR 暫存器。若要直接讀取，必須透過 Ring-0 核心驅動程式，而多數競技遊戲防作弊會攔截或警示這類驅動。

因此 Aura Studio **預設維持純使用者模式**（`pawnio_enabled = false`），透過 HWiNFO64 共享記憶體或 LibreHardwareMonitor WMI 讀取；若您想省去多開監控軟體，直接開啟 **應用程式設定 → PawnIO** 開關即可自動下載、驗章並安裝官方簽章驅動與模組，之後隨時可在設定中一鍵 **解除安裝驅動**。

補充：若多顆機殼風扇接在同一條無源 1 分 3 PWM 分接線上，因為只有主風扇接通 Pin 3 測速腳位，主機板接頭實體上本來就只會回報 1 組轉速。

</details>

<details>
<summary><strong>2. HWiNFO64、LibreHardwareMonitor 與可選 PawnIO 該選哪個？</strong></summary>
<br />

- **常玩帶嚴格防作弊的遊戲（ACE / Vanguard / FACEIT / EAC / BattlEye）**：維持 PawnIO 關閉，搭配 **HWiNFO64 共享記憶體**（延遲 `< 0.05 ms`）。
- **平時已有執行 LibreHardwareMonitor / OpenHardwareMonitor**：維持 PawnIO 關閉，Aura Studio 會自動經由 WMI 讀取。
- **不想多開監控工具、需要直讀 CPU 溫度與機殼風扇**：直接開啟 **應用程式設定 → PawnIO** 開關，程式會自動下載、驗證簽章並經由 UAC 安裝官方驅動與 `.bin` 模組，隨時支援一鍵 **解除安裝驅動**。

</details>

<details>
<summary><strong>3. 燈光閃爍或與華碩 Armoury Crate / Aura Sync 搶控制權怎麼處理？</strong></summary>
<br />

若電腦安裝過華碩 Armoury Crate 或 Aura Sync，背景服務 `LightingService` 會與 Aura Studio 同時對同一個 USB HID 控制器送出封包，導致燈光閃爍。

- **臨時停止**：Aura Studio 偵測到衝突時會在頂部顯示警示列，點選 **「停止 LightingService」** 即可（或在「應用程式設定 → 硬體診斷」操作；停止系統服務需系統管理員權限）。
- **徹底停用且 100% 可逆（推薦）**：以**系統管理員身分**開啟 PowerShell 執行隨附腳本。腳本不會解除安裝任何華碩軟體，變更前會先將原始服務狀態備份至 `%APPDATA%\AuraStudio\asus_switch_backup.json`：

```powershell
# 檢視目前華碩服務狀態（唯讀，免系統管理員）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1

# 僅停用燈控衝突服務（LightingService 與 GameSDK Service）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# 停用全部華碩背景服務與排程工作（不影響 BIOS Q-Fan；加 -KeepFanControl 可保留華碩風扇服務）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# 一鍵還原所有華碩服務與排程工作回原本狀態
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

</details>

<details>
<summary><strong>4. 設定檔儲存在哪裡？重灌系統怎麼備份？</strong></summary>
<br />

所有設定（燈效參數、自訂預設、3D 機殼比例與配置、燈珠數量、主題、字型與字級縮放、自訂全域快速鍵、語言與 `pawnio_enabled` 開關）都儲存在這一個 JSON 檔案：

```text
%APPDATA%\AuraStudio\config.json
```

換機或重灌系統時直接備份並還原該檔案即可。

</details>

<details>
<summary><strong>5. 沒有華碩主機板或支援的 RTX 顯示卡也能試用嗎？</strong></summary>
<br />

可以。內建的 **虛擬展示模式** 提供 3 組虛擬主機板 ARGB 分區與 1 張虛擬 RTX 5070 Ti。未偵測到相容硬體時會自動啟用，也可在 **「應用程式設定 → 渲染與效能」** 中手動開關。

</details>

---

<a id="dev"></a>
## 架構與工程文件

### 系統架構概覽

```mermaid
flowchart LR
    subgraph UI["原生桌面層 (Windows User-Mode)"]
        NSH["NSH Direct2D UI (3D 環繞機殼與 5 頁面)"]
        TRAY["Win32 系統匣 + 全域快速鍵"]
    end

    subgraph CORE["狀態與燈光核心"]
        STORE["AppStore Signals (即時同步與試看沙盒)"]
        ENGINE["AuraEngine (30 FPS / Gamma 2.2 / 128 預設)"]
    end

    subgraph HAL["硬體抽象層 (使用者模式 HAL)"]
        ASUS["ASUS Aura USB HID (HidUsb.sys)"]
        NVAPI["NVIDIA NVAPI I2C (nvapi64.dll)"]
        DEMO["Virtual Demo 虛擬控制器"]
    end

    subgraph TELEM["感測器遙測 (預設使用者模式 + 可選 PawnIO)"]
        GPU["NVML / DXGI / ADL2 (顯示卡溫度與轉速)"]
        AUDIO["WASAPI 音訊峰值 (聲波律動)"]
        SENS["HWiNFO64 SM2 / LHM WMI (預設)"]
        PAWN["可選 PawnIO (預設關閉，開啟自動安裝)"]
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
    PAWN -.->|"僅 pawnio_enabled = true"| ENGINE
    ENGINE -.->|"1 Hz 狀態與遙測快照"| STORE
```

### 工程文件索引

所有工程規格文件統一以英文撰寫，並與 Rust 原始碼逐項核對：

| 文件 | 內容說明 |
| :--- | :--- |
| **[docs/README.md](docs/README.md)** | 工程文件總索引、閱讀路線與維護規範 |
| **[docs/architecture.md](docs/architecture.md)** | 系統分層架構、執行緒模型、鎖定順序與生命週期 |
| **[docs/ui-design.md](docs/ui-design.md)** | 深/淺色設計 Token、Direct2D 效能規則與 3D 機殼投影演算法 |
| **[docs/frontend-backend-protocol.md](docs/frontend-backend-protocol.md)** | 前後端互動時序、`AppStore` 訊號清單與 `config.json` Schema |
| **[docs/hardware-protocols.md](docs/hardware-protocols.md)** | ASUS HID / NVAPI I2C 協定細節、使用者模式遙測、可選 PawnIO ABI 與防作弊說明 |
| **[AGENTS.md](AGENTS.md)** | 開發者與 AI Agent 協作手冊、硬體安全紅線與建置驗證流程 |

### 目錄結構

```text
aura-studio/
├── assets/
│   ├── icon.ico                     # 程式與系統匣圖示（編譯期嵌入 Win32 Resource ID 1）
│   └── logo.png                     # 標題列與關於頁圖示（256×256 PNG）
├── docs/
│   ├── README.md                    # 工程文件索引（英文）
│   ├── architecture.md              # 系統架構與執行緒併發模型
│   ├── ui-design.md                 # 介面設計規範與 3D 機殼渲染規格
│   ├── frontend-backend-protocol.md # 前後端狀態與互動協定
│   ├── hardware-protocols.md        # 硬體協定、感測器遙測與可選 PawnIO
│   ├── assets/
│   │   └── hero-banner.jpg          # 頂部硬體展示圖
│   └── screenshots/                 # 原生介面截圖（深/淺色編輯頁、預設、裝置、設定）
├── scripts/
│   ├── install_aura_studio.ps1      # 安裝至 %LOCALAPPDATA%\Programs\AuraStudio 並建立開始功能表捷徑
│   └── switch_from_asus.ps1         # 100% 可逆的華碩服務與排程工作切換腳本
├── src/
│   ├── main.rs                      # Windows GUI 進入點（無主控台視窗）
│   ├── lib.rs                       # 應用程式根元件、系統匣派送、可自訂全域快速鍵、主螢幕置中視窗、單一執行個體喚醒
│   ├── store.rs                     # 響應式 AppStore（26 訊號）、試看沙盒、預設還原/重新命名、連續字級、非同步重新整理
│   ├── i18n.rs                      # 4 種介面語言詞庫（EN / 简中 / 繁中 / 日本語）與系統語言偵測
│   ├── tray_win32.rs                # 獨立 Win32 系統匣執行緒、動態快速鍵選單、預設選單、休眠喚醒與 USB 重連監聽
│   ├── hal/                         # ASUS Aura USB HID、NVIDIA NVAPI I2C、虛擬展示控制器
│   ├── engine/                      # 30 FPS 燈光引擎、14 種燈效、Gamma 2.2 LUT、128 組預設、衝突防護
│   ├── telemetry/                   # NVML/ADL2/DXGI、CPU/記憶體、HWiNFO64 SM2、LHM WMI、華碩 BIOS Q-Fan WMI、WASAPI、可選 PawnIO（含 10 點 SmartFan IV）
│   └── ui/                          # 無邊框標題列、可收合側邊欄、純 Rust 3D 環繞機殼（preview + preview_3d）與 5 個主頁面（含獨立關於頁）
├── build.rs                         # 嵌入 Windows 圖示與 PE 版本中繼資料
├── Cargo.toml                       # Rust 2024 專案清單
├── LICENSE                          # MIT + NO CLAUDE 授權條款（MITNC-1.0）
├── README.md                        # 英文主 README
├── README.zh-CN.md                  # 簡體中文 README
├── README.zh-TW.md                  # 繁體中文 README
├── README.ja.md                     # 日文 README
├── AGENTS.md                        # 開發者與 AI Agent 工程手冊
└── CLAUDE.md                        # AI 工具入口指標（@AGENTS.md）
```

---

## 授權條款

Aura Studio 採用 **[MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)**（`LicenseRef-MITNC-1.0`）授權發佈，完整條款請見 [`LICENSE`](LICENSE)。

---

<div align="center">
  <sub>Built with <strong>Rust + Direct2D</strong> · 預設純使用者模式 · 按需可選官方簽章 PawnIO · MITNC-1.0</sub>
</div>
