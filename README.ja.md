<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **[日本語](README.ja.md)**

<br />

<img src="assets/logo.png" alt="Aura Studio Logo" width="112" />

<h1>Aura Studio</h1>

<p>
  <strong>デフォルトで純粋ユーザーモード動作する軽量・ネイティブ Windows ARGB ライティングコンソール</strong><br />
  Rust + Direct2D 製。Electron 不使用・カーネルドライバ非同梱・アンチチートと競合しない設計
</p>

<p>
  <a href="https://github.com/Awoodwhale/aura-studio/releases/latest"><img src="https://img.shields.io/github/v/release/Awoodwhale/aura-studio?style=flat-square&color=06B6D4&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-2024_Edition-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-10_%2F_11_x64-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/UI-Direct2D_Native-06B6D4?style=flat-square" alt="Direct2D Native" />
  <img src="https://img.shields.io/badge/Default-Pure_User--Mode-10B981?style=flat-square" alt="既定ユーザーモード" />
  <img src="https://img.shields.io/badge/Anti--Cheat-Safe_by_Default-22C55E?style=flat-square" alt="既定アンチチート安全" />
  <img src="https://img.shields.io/badge/Presets-128_Built--in-8B5CF6?style=flat-square" alt="128 種類の内蔵プリセット" />
  <img src="https://img.shields.io/badge/UI_Languages-4-EC4899?style=flat-square" alt="4 言語対応" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MITNC--1.0-6366F1?style=flat-square" alt="MITNC-1.0 ライセンス" /></a>
</p>

<p>
  <a href="#why">特徴と比較</a> ·
  <a href="#screenshots">画面プレビュー</a> ·
  <a href="#features">主な機能</a> ·
  <a href="#hardware">対応ハードウェア</a> ·
  <a href="#quickstart">導入手順</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#dev">設計・開発ドキュメント</a>
</p>

<br />

<img src="docs/assets/hero-banner.jpg" alt="Aura Studio — 6基のARGBファンとRTX GPUの同期ライティング" width="100%" />

<sub><em>6基の ARGB ケースファンと RTX GPU を「Vaporwave Sunset」で同期点灯したイメージ。</em></sub>

<br /><br />

<img src="docs/screenshots/studio-dark.png" alt="Aura Studio ダークモード — ライティング編集画面" width="100%" />

<sub><em>ネイティブ Direct2D デスクトップ UI（ダークモード）。360° 3D オービットケース表示と 14 種類のエフェクト。</em></sub>

</div>

---

<a id="why"></a>
## なぜ Aura Studio を作ったのか

PC ケースのライティングを少し整えたいだけなのに、メーカー純正の RGB ソフトは数百 MB のインストールを要求し、7〜10 個ものサービスやタスクが常駐します。さらに Ring-0 カーネルドライバが入ってゲームのアンチチートとぶつかったり、ファンと GPU の点滅タイミングがズレたりすることも少なくありません。

**Aura Studio** は **Rust + Direct2D** で書かれた単体実行ファイルです。Electron や WebView2 は使わず、`.sys` カーネルドライバも同梱しません。タスクトレイ格納時はほぼ CPU / GPU を消費せずに動作します。

| 比較項目 | 一般的なメーカー純正 RGB ツール | Aura Studio |
| :--- | :--- | :--- |
| **サイズと常駐負荷** | 数百 MB〜数 GB。多数のバックグラウンドサービス・テレメトリ・タスクが常駐 | **単一バイナリで動作**。トレイ格納中は UI 描画とテレメトリのポーリングを自動停止 |
| **カーネルドライバ / アンチチート** | `WinRing0` / `AsIO3` などの Ring-0 ドライバを同梱し、アンチチート競合や BSOD の原因になりやすい | **デフォルトで 100% ユーザーモード**（`pawnio_enabled = false`）。ACE / Vanguard / FACEIT / EAC / BattlEye と競合なし |
| **UI ランタイム** | WebView / Electron ベースが多く、起動が遅くメモリ消費が大きい | **ネイティブ Rust + Direct2D**。即座に起動し、非表示時や別タブでは描画を停止 |
| **複数デバイスの同期** | マザーボードのファンと GPU が別々に動き、ブリージングやパルスの位相がズレる | **共通の 30 FPS クロック**。128 種類の内蔵プリセットすべてでファンと GPU の位相を同期 |
| **編集のしやすさ** | 「チャンネル 1 / 2」の番号だけで推測しながら調整し、元に戻しにくい | **360° 3D オービットケース直選択** + **プレビュー専用サンドボックス** + **ワンクリック初期値復元** |
| **メーカー混在環境** | マザーボード用と GPU 用で別ソフトが競合し、LED がちらつく | **ASUS Aura USB マザーボード + 対応 NVIDIA RTX GPU を一括管理**。仮想デモモード内蔵 |

---

<a id="screenshots"></a>
## 画面プレビュー

### ダーク / ライトテーマ対応（ライティングスタジオ）

プライマリディスプレイ中央に表示される Windows 11 フレームレスウィンドウ（`40pt` タイトルバー）で **ダーク / ライト / システム連動** テーマに対応。左サイドバーは `64px` のアイコンバーに折りたためます。純 Rust 製の 3D オービットケースはテーマに応じて自動切替され、**ダークモードではオブシディアンブラック、ライトモードではスノーホワイトのパノラマケース**になります。

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-dark.png" alt="Aura Studio ダークモード — ライティングスタジオ" width="100%" /><br />
      <sub><strong>ダークモード</strong> · 夜間でも眩しくない配色。オブシディアン 3D オービットケースと 14 種類のエフェクト</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/studio-light.png" alt="Aura Studio ライトモード — ライティングスタジオ" width="100%" /><br />
      <sub><strong>ライトモード</strong> · 日中でも見やすい高コントラスト配色とスノーホワイト 3D パノラマケース</sub>
    </td>
  </tr>
</table>

### プリセットギャラリー（128 種類の内蔵テーマ & チューニングガイド）

**全体・ファン・2 ゾーン配色（78 種類）** と **GPU 専用 RTX テーマ（50 種類）** の計 **128 種類** を 7 カテゴリで収録。8 個の定番レシピと 5 つの調整ポイントをまとめた **ライティングガイド** も内蔵し、カスタムプリセットはカード上で **インライン名前変更** ができます。

<div align="center">
  <img src="docs/screenshots/presets.png" alt="Aura Studio プリセットギャラリー" width="100%" /><br />
  <sub><strong>プリセット画面</strong> · カラーパレット表示、カテゴリ絞り込み、GPU 単体適用、カスタムプリセット保存＆インライン名前変更</sub>
</div>

### デバイス計測・水冷ポンプ & 読取専用 BIOS ファンカーブ

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices.png" alt="Aura Studio デバイス情報とリアルタイム冷却計測" width="100%" /><br />
      <sub><strong>デバイス情報と冷却計測</strong> · 管理者権限不要の RTX GPU 計測、<code>AIO_PUMP</code>・ケースファンの RPM / PWM %、未接続ヘッダー一覧</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/devices-curves.png" alt="Aura Studio 読取専用 BIOS ファンカーブ" width="100%" /><br />
      <sub><strong>読取専用 BIOS ファンカーブ</strong> · 10 点 Nuvoton SmartFan IV・ASUS BIOS Q-Fan の <code>20°C–100°C</code> カーブと現在の CPU 温度ライン</sub>
    </td>
  </tr>
</table>

### フォント設定・環境設定 & 独立 About 画面

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings.png" alt="Aura Studio フォントとアプリ設定" width="100%" /><br />
      <sub><strong>一般設定とフォント管理</strong> · テーマ・4 言語切替、カスタムグローバルホットキー録音、5 種類の書体プリセット、<code>80%–135%</code> スライダー、ローカルフォント読込</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings-about.png" alt="Aura Studio 独立 About ページ" width="100%" /><br />
      <sub><strong>独立 About ページ</strong> · サイドバー 5 番目のオープンソース紹介画面（バージョン・計測状態バッジ、GitHub / Releases / Issues リンク、6 つのコア機能カード、対応ハードウェア表）</sub>
    </td>
  </tr>
</table>

---

<a id="features"></a>
## 主な機能

- **純 Rust 製 360° 3D オービットケースプレビュー**
  - Direct2D ネイティブ描画の透視 3D ケースステージ。ドラッグで **360° 水平回転** と **チルト** を自在に操作でき、右下 HUD で **Auto-Orbit（自動回転）** と **視点リセット** を切り替えられます。テーマに連動してライトモードは **スノーホワイト**、ダークモードは **オブシディアン** ビルドへ自動変化します。
  - どの角度からでも 3D ケース内のファン、水冷ヘッド、LED ストリップ、GPU をクリックして直接ゾーンを選択できます。
  - **レイアウト編集** モードではドラッグでパーツ配置を実機に合わせたり、ファンの設置面（天面ラジエーター、側面・底面・前面吸気、背面排気）や GPU の横置き / 縦置きを切り替えられます。
  - ケースの端をドラッグして縦横比を自由に変更でき、**コンパクト** / **ミドルタワー** / **ワイドケース** の 3 比率も用意。折りたたみ時・別ページ表示時・単色 / 消灯時は高頻度描画を自動停止します。

- **14 種類のエフェクト + 128 種類の同期プリセット**
  - **14 モード**：
    - *基本*: 単色 (Static)、呼吸 (Breathing)、カラーサイクル (Color Cycle)、消灯 (Off)
    - *アンビエント*: オーロラシルク、グラデーションウェーブ、プラズマフロー、スターライト
    - *ダイナミック*: レインボーウェーブ、ネオンパルス、コメット、サイバーエンバー
    - *連動*: **温度連動 (Temperature Sync)**（GPU 温度または CPU 負荷に応じて発色）、**オーディオ連動 (Audio Reactive)**（Windows WASAPI で再生音のピークに連動）
  - **128 種類の内蔵プリセット**: **78 種類の全体・ファン・2 ゾーン配色**と **50 種類の GPU 専用 RTX プリセット** を用意。GPU 専用プリセットは既定で GPU のみを更新し、ワンクリックで全体同期にも切り替えられます。カスタムプリセットは保存、**インライン名前変更**、削除に対応。

- **カラースタジオ・試写サンドボックス・初期値復元**
  - 3 色パレット（メイン / サブ / アクセント）、2D HSB ピッカー、色相バー、Hex 入力、12 色のスウォッチ、リアルタイム波形バーを搭載。
  - **Gamma 2.2 補正** が既定でオン（実機 LED 出力にのみ適用、画面プレビューは sRGB のまま）。低輝度時の白飛びや色ズレを抑えます。
  - **プレビュー専用サンドボックス** を有効にすると、実機の LED を変更せず 3D ケース上だけで色や速度を試せます。確定時のみ **ハードウェアに適用**、取り消す場合は **破棄** をクリックするだけです。
  - ツールバーの **初期値に戻す** から、いつでも選択中プリセットの元の色・パラメータに戻せます。

- **既定は純粋ユーザーモード、BIOS Q-Fan カーブ表示 & ワンクリック任意 PawnIO**
  - 既定（`pawnio_enabled = false`）では Windows 標準 `HidUsb.sys`、NVIDIA 公式 `nvapi64.dll` / `nvml.dll`、DXGI / AMD ADL2、WASAPI、読み取り専用 HWiNFO64 共有メモリ / LHM WMI、および読み取り専用 ASUS BIOS WMI（Windows 標準 `wmiacpi.sys`）のみを使用します。**Ring-0 カーネルドライバは一切導入・ロードされず**、Tencent ACE / Riot Vanguard / FACEIT / EAC / BattlEye と競合しません。
  - 対応する ASUS マザーボードでは、管理者権限なしで **デバイス情報** 画面に **読み取り専用の BIOS Q-Fan カーブ** を表示します（各ヘッダの PWM/DC/AUTO モード、プロファイル、温度ソース、下限回転数、`20°C–100°C` Direct2D 温度-デューティ比グラフを表示。書き込みゼロ、起動時と手動更新時のみ取得）。任意 PawnIO 有効時は **10 点 Nuvoton `NCT6701D` SmartFan IV** ハードウェアカーブの統合、ASUS `AIO_PUMP` ヘッダとリアルタイム PWM デューティ比の正確な表示、設定済み `0 RPM` ヘッダのコンパクト表示にも対応します。
  - HWiNFO64 を常駐させずに CPU 温度とマザーボード/ケースファン回転数を直接取得したい場合は、**設定 → PawnIO** のスイッチをオンにするだけ（または **PawnIO を自動インストール** をクリック）。**リアルタイムのダウンロード進捗バー**（進捗率・MB 数・転送速度）を表示しながら公式署名済み `PawnIO_setup.exe` と `.bin` センサーモジュール（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`）を自動取得・Authenticode 検証し、Windows 標準の UAC 確認を経て導入します。設定画面の **ドライバ削除** からいつでも 1 クリックでアンインストールできます。

- **デスクトップ常駐機能、カスタムホットキー & タイポグラフィ**
  - **ダーク / ライト / システム連動** テーマ、**4 言語 UI**（English / 简体中文 / 繁體中文 / 日本語。既定は OS 言語に自動追従）、プライマリ画面中央でのウィンドウ起動、さらにサイドバー 5 番目の **独立 About ページ**（機能一覧・対応ハードウェア表・GitHub / Releases / Issues リンク）を搭載。
  - デフォルトで **Segoe UI Variable + Noto Sans SC** を採用（DirectWrite の CJK 太字滲みを抑えた Medium ウェイト設計）。**5 種類のフォントプリセット**、**`80%–135%` 連続文字サイズスライダー**と 4 段階クイック倍率（`92%` / `100%` / `108%` / `115%`）、検索可能なシステムフォント一覧、ローカル `.ttf` / `.otf` 読み込みに対応します。
  - **カスタマイズ可能なグローバル点灯切替ホットキー**（既定 **`Ctrl + Alt + L`**）：**設定 → 一般** で任意の修飾キー組み合わせまたは `F1–F24` を直接録音でき、OS への即時再登録・競合検知・トレイメニューおよび About 画面への動的同期に対応。
  - ネイティブ Win32 タスクトレイ常駐：閉じるボタンでのトレイ格納、`--minimized` サイレント自動起動、右クリックメニューからのプリセット切替、スリープ復帰・USB 再接続後の自動復旧、Explorer 再起動時のトレイアイコン復元に対応。

---

<a id="hardware"></a>
## 対応ハードウェアとセンサー

| カテゴリ | 対応範囲 | 実装方式 |
| :--- | :--- | :--- |
| **マザーボード ARGB** | **ASUS Aura USB HID コントローラ**<br>実機確認: `TUF GAMING B850M-PLUS WIFI7`（`0B05:1BED`）。Gen1〜Gen5（`0x18F3`, `0x1939`, `0x19AF`, `0x1AA6`, `0x1BED`, `0x1B29`）、旧型（`0x1867`, `0x1872`, `0x18A3`, `0x18A5`, `0x1889`）、および新型 ASUS ボード向けヒューリスティック検出に対応。 | 純粋ユーザーモード Win32 HID（`HidUsb.sys`）。ASUS `LightingService` や Armoury Crate 不要。 |
| **GPU RGB** | **NVIDIA RTX GPU**: Gainward / GALAX / Palit `0x51` および Palit / Gainward `0x49` I2C プロトコル（実機確認: Gainward RTX 5070 Ti `10B0:205C`）。 | 純粋ユーザーモードで `nvapi64.dll` を動的ロード（100 kHz I2C）。書き込み前に PCI ID と読み取り専用 MCU レジスタ指紋を検証し、揮発 RAM のみ更新（Flash 書き換えなし）。 |
| **GPU テレメトリ** | **NVIDIA**（温度、使用率、消費電力、VRAM、個別ファン RPM、セミファンレス停止判定）<br>**AMD Radeon / Intel**（DXGI で基本情報取得、AMD は ADL2 で温度・使用率・ファン回転数に対応） | 純粋ユーザーモード `nvml.dll`（管理者権限不要）。非 NVIDIA 環境では Windows DXGI + 動的 `atiadlxx.dll` へフォールバック。 |
| **CPU 温度・ケースファン** | マザーボードの CPU ファン、水冷ポンプ、ケースファン RPM、CPU パッケージ温度 | **デフォルト（ユーザーモード）**: **HWiNFO64 共有メモリ**（`< 0.05 ms`、アンチチート競合なし）または **LibreHardwareMonitor / OpenHardwareMonitor WMI**。<br>**任意オプトイン（設定 → PawnIO）**: オンにするだけでリアルタイム進捗バー付きで公式署名 **PawnIO** ドライバ（`PawnIO_setup.exe`）と `.bin` モジュール（`AMDFamily17.bin`, `IntelMSR.bin`, `LpcIO.bin`）を自動取得・Authenticode 検証・インストール。設定から 1 クリックで **ドライバ削除** 可能。 |
| **BIOS Q-Fan カーブ（読み取り専用）** | 対応 ASUS マザーボード（`CPU_FAN`, `CHA_FAN1–4`, `AIO_PUMP`, `W_PUMP+` など） | 純粋ユーザーモードの読み取り専用 WMI（Windows 標準 `wmiacpi.sys` 経由で管理者不要・書き込みゼロ）。PawnIO 有効時は 10 点 Nuvoton `NCT6701D` SuperIO SmartFan IV カーブ、正確な `AIO_PUMP` 判定、リアルタイム PWM デューティ比と自動統合します。 |
| **実機なしでの試用** | 64-bit Windows 10 / 11 PC 全般 | 内蔵の **仮想デモモード**（仮想マザーボード 3 ゾーン + 仮想 RTX 5070 Ti）。対応機器がない場合は自動起動し、設定画面から手動切替も可能。 |

---

<a id="quickstart"></a>
## 導入手順

### 方法 A: ビルド済みリリースを使う（推奨）

Rust 環境は不要です。[**GitHub Releases**](https://github.com/Awoodwhale/aura-studio/releases/latest) から最新版をダウンロードしてください。

- **単体ポータブル EXE（`aura-studio-v1.2.0-windows-x64.exe`）**: そのままダブルクリックで起動できます。
- **フル ZIP パッケージ（`aura-studio-v1.2.0-windows-x64.zip`）**: 実行ファイル、ドキュメント、インストール用スクリプト、ASUS サービス切替スクリプトを含みます。展開後そのまま起動するか、以下で `%LOCALAPPDATA%\Programs\AuraStudio` へ導入してスタートメニューにショートカットを作成できます：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

> リリースには `SHA256SUMS.txt` が添付されています。PowerShell の `Get-FileHash .\aura-studio-v1.2.0-windows-x64.exe -Algorithm SHA256` で検証できます。

### 方法 B: ソースからビルドする

必要環境: 64-bit Windows 10 / 11、Rust ツールチェーン（`rustup`、Rust 2024 edition）、Visual Studio C++ Build Tools（MSVC）。

```powershell
# 1. ユニットテスト実行（実機ハードウェア不要）
cargo test --lib

# 2. リリースビルド（target\release\aura-studio.exe を生成）
cargo build --release

# 3. %LOCALAPPDATA%\Programs\AuraStudio へインストール＆ショートカット更新
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1

# インストール後すぐに起動する場合
powershell -ExecutionPolicy Bypass -File .\scripts\install_aura_studio.ps1 -Launch
```

ウィンドウを出さずにタスクトレイへ静かに起動（自動起動向け）：

```powershell
& "$env:LOCALAPPDATA\Programs\AuraStudio\aura-studio.exe" --minimized
```

> **`%LOCALAPPDATA%\Programs\AuraStudio` へのインストールを推奨する理由**
> リポジトリ内の `target\release\` から直接実行すると、`cargo clean` でショートカットや自動起動が切れます。また制限付きフォルダ内で生成された実行ファイルは Low Integrity ACL を引き継ぎ、`Global\HWiNFO_SENS_SM2` を読めない場合があります。`install_aura_studio.ps1` は通常の Medium Integrity 領域へコピーし、ショートカットを正しく維持します。

### CPU 温度とケースファン回転数の取得設定

#### 方法 1: 純粋ユーザーモード（デフォルト・アンチチート安全）

- **HWiNFO64（推奨）**：
  1. **HWiNFO64** を **Sensors-only** で起動します。
  2. HWiNFO64 の設定で **Shared Memory Support** を有効にします（Free / Pro 両対応）。
  3. Aura Studio の **デバイス情報** ページで **デバイスを更新** を押すと即座に反映されます（取得遅延 `< 0.05 ms`、Aura Studio 側でカーネルドライバ不要）。
- **LibreHardwareMonitor / OpenHardwareMonitor**：
  - バックグラウンドで起動したまま **デバイスを更新** を押すと、WMI 経由で自動取得されます。

#### 方法 2: 任意 PawnIO による直接取得（既定オフ・ワンクリック自動セットアップ）

HWiNFO64 を常駐させずに CPU 温度とマザーボード/ケースファン回転数を直接読み取りたい場合でも、手動ダウンロードは不要です：

1. Aura Studio の **設定 → PawnIO** をオンにします（設定または **デバイス情報** のファンカードにある **PawnIO を自動インストール** を押しても同様に実行できます）。
2. ドライバや署名モジュールが未導入の場合、Aura Studio が進捗バー・MB 数・転送速度をリアルタイム表示しながら公式 GitHub リリースから `PawnIO_setup.exe`（`namazso/PawnIO.Setup`）を自動ダウンロードし、PE ヘッダと Windows Authenticode 署名を検証したうえで UAC 確認を経てインストールします。続けて公式署名 `.bin` モジュール（`AMDFamily17.bin`、`IntelMSR.bin`、`LpcIO.bin`、`namazso/PawnIO.Modules`）を `%APPDATA%\AuraStudio\pawnio\modules\` に自動配置します。
3. 完了すると即座に接続し、CPU 温度とマザーボード/ケースファン回転数を表示します（利用できない場合は自動で HWiNFO64 / WMI へフォールバックします）。
4. やめたいときはスイッチをオフに戻せばハンドルが即座に閉じられ純粋ユーザーモードへ復帰します。ドライバ自体を消したい場合は **設定** の **ドライバ削除** ボタンで 1 クリック削除できます。

> **アンチチートに関する注意：** PawnIO は**既定でオフ**（`pawnio_enabled = false`）であり、Aura Studio に `.sys` ドライバは同梱されていません。オフのままではダウンロードも導入も行われず、`PawnIOLib.dll` のロードや `\\.\PawnIO` へのアクセスも一切発生しません。PawnIO は `WinRing0` と異なり署名済みモジュールのみを実行する設計ですが、カーネルドライバであることには変わりありません。厳格なカーネル型アンチチート（Tencent ACE、Riot Vanguard、FACEIT、EAC、BattlEye）を使うゲームをプレイする場合は**オフのまま**（または **ドライバ削除** でアンインストール）にしてください。

---

<a id="faq"></a>
## よくある質問 (FAQ)

<details>
<summary><strong>1. なぜデフォルトで CPU 温度やケースファン回転数を直接読み取らないのですか？</strong></summary>
<br />

Windows では一般のユーザーモードアプリからマザーボード上の SuperIO チップ（Nuvoton NCT679x / NCT6687D など）や CPU MSR へ直接アクセスできません。直接読み取るには Ring-0 カーネルドライバが必要になり、競技系ゲームのアンチチートに検知・ブロックされるリスクが生じます。

そのため Aura Studio は **既定で純粋ユーザーモード**（`pawnio_enabled = false`）を維持し、HWiNFO64 共有メモリや LibreHardwareMonitor WMI を使います。他ツールを常駐させたくない場合は **設定 → PawnIO** をオンにするだけで公式署名ドライバとモジュールの取得・署名検証・インストールが自動完了し、不要になれば設定の **ドライバ削除** でいつでも 1 クリック削除できます。

補足: 複数ファンをパッシブな PWM 分岐ケーブルに繋いでいる場合、Pin 3 の回転数信号は 1 台分しか戻らないため、マザーボードのヘッダ単位で 1 つの RPM のみが表示されます。

</details>

<details>
<summary><strong>2. HWiNFO64・LibreHardwareMonitor・任意 PawnIO のどれを選ぶべきですか？</strong></summary>
<br />

- **厳格なアンチチート付きゲームを遊ぶ場合（ACE / Vanguard / FACEIT / EAC / BattlEye）**: PawnIO はオフのまま **HWiNFO64 共有メモリ** を推奨します（`< 0.05 ms`）。
- **すでに LibreHardwareMonitor / OpenHardwareMonitor を動かしている場合**: PawnIO オフのまま WMI 経由で自動連携できます。
- **別ソフトを常駐させず直接取得したい場合**: **設定 → PawnIO** をオンにしてください（UAC 確認を経て公式署名ドライバと `.bin` モジュールを自動取得・検証・導入します。いつでも **ドライバ削除** でアンインストール可能です）。

</details>

<details>
<summary><strong>3. LED がちらつく・ASUS Armoury Crate / Aura Sync と競合する場合は？</strong></summary>
<br />

ASUS Armoury Crate や Aura Sync が入っている環境では、バックグラウンドの `LightingService` と Aura Studio が同じ USB HID 機器へ同時送信するため LED がちらつきます。

- **一時的な停止**: 競合検出時に上部バナーの **LightingService を停止** を押してください（設定 → ハードウェア診断からも実行可能。サービス停止には管理者権限が必要です）。
- **100% 元に戻せる切替（推奨）**: **管理者権限の PowerShell** で付属スクリプトを実行します。ソフトのアンインストールは行わず、変更前の状態を `%APPDATA%\AuraStudio\asus_switch_backup.json` に自動保存します：

```powershell
# 現在の ASUS サービス状態を確認（読み取り専用・管理者不要）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1

# ライティング競合サービスのみ無効化（LightingService / GameSDK Service）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly

# 全 ASUS バックグラウンドサービスとタスクを無効化（BIOS Q-Fan は有効。-KeepFanControl でファン制御を維持）
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus

# 全 ASUS サービスとスケジュールタスクを元の状態へ完全復元
powershell -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
```

</details>

<details>
<summary><strong>4. 設定ファイルはどこに保存されますか？</strong></summary>
<br />

エフェクト、カスタムプリセット、3D ケース比率・レイアウト、LED 数、テーマ、フォントと文字サイズ倍率、カスタムグローバルホットキー、言語、`pawnio_enabled` を含む全設定が 1 つの JSON ファイルに保存されます：

```text
%APPDATA%\AuraStudio\config.json
```

PC 移行や OS 再インストール時はこのファイルだけをバックアップ・復元してください。

</details>

<details>
<summary><strong>5. ASUS マザーボードや対応 RTX GPU がなくても試せますか？</strong></summary>
<br />

はい。内蔵の **仮想デモモード**（仮想マザーボード 3 ゾーン + 仮想 RTX 5070 Ti）により、対応機器が接続されていない PC でも自動で起動し、3D オービットケース操作と 128 種類のプリセットをすべて試せます。**設定 → レンダリングとパフォーマンス** から手動切替も可能です。

</details>

---

<a id="dev"></a>
## 設計・開発ドキュメント

### システム構成図

```mermaid
flowchart LR
    subgraph UI["ネイティブデスクトップ層 (Windows User-Mode)"]
        NSH["NSH Direct2D UI (3D オービットケース & 5 画面)"]
        TRAY["Win32 タスクトレイ + グローバルホットキー"]
    end

    subgraph CORE["状態管理 & ライティングエンジン"]
        STORE["AppStore Signals (即時同期 & 試写サンドボックス)"]
        ENGINE["AuraEngine (30 FPS / Gamma 2.2 / 128 プリセット)"]
    end

    subgraph HAL["ハードウェア抽象層 (ユーザーモード HAL)"]
        ASUS["ASUS Aura USB HID (HidUsb.sys)"]
        NVAPI["NVIDIA NVAPI I2C (nvapi64.dll)"]
        DEMO["Virtual Demo 仮想コントローラ"]
    end

    subgraph TELEM["テレメトリ (既定ユーザーモード + 任意 PawnIO)"]
        GPU["NVML / DXGI / ADL2 (GPU 温度 & ファン)"]
        AUDIO["WASAPI ピークメータ (オーディオ連動)"]
        SENS["HWiNFO64 SM2 / LHM WMI (既定)"]
        PAWN["任意 PawnIO (既定オフ・自動導入対応)"]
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
    PAWN -.->|"pawnio_enabled = true 時のみ"| ENGINE
    ENGINE -.->|"1 Hz 状態・テレメトリスナップショット"| STORE
```

### エンジニアリングドキュメント一覧

開発者向け仕様書はすべて英語で記述し、Rust ソースコードと照合して保守しています。

| ドキュメント | 内容 |
| :--- | :--- |
| **[docs/README.md](docs/README.md)** | ドキュメント目次、役割別ガイド、アセット構成と保守ルール |
| **[docs/architecture.md](docs/architecture.md)** | レイヤー構造、OS スレッド構成、同期プリミティブ、ロック順序、ライフサイクル |
| **[docs/ui-design.md](docs/ui-design.md)** | ライト/ダーク配色トークン、Direct2D 描画規約、3D ケース投影計算、UX フロー |
| **[docs/frontend-backend-protocol.md](docs/frontend-backend-protocol.md)** | UI・バックエンド間の連携シーケンス、`AppStore` シグナル一覧、`config.json` スキーマ |
| **[docs/hardware-protocols.md](docs/hardware-protocols.md)** | ASUS HID / NVAPI I2C プロトコル、ユーザーモード計測、任意 PawnIO ABI、アンチチート方針 |
| **[AGENTS.md](AGENTS.md)** | 開発者・AI エージェント向け開発規約、ハードウェア安全ルール、ビルド/検証手順 |

### ディレクトリ構成

```text
aura-studio/
├── assets/
│   ├── icon.ico                     # アプリ＆トレイアイコン（Win32 Resource ID 1 として埋め込み）
│   └── logo.png                     # タイトルバー＆バージョン情報ロゴ（256×256 PNG）
├── docs/
│   ├── README.md                    # 開発ドキュメント目次（英語）
│   ├── architecture.md              # アーキテクチャとスレッドモデル
│   ├── ui-design.md                 # UI 設計規約と 3D ケース描画仕様
│   ├── frontend-backend-protocol.md # 状態管理とイベント連携仕様
│   ├── hardware-protocols.md        # ハードウェアプロトコル・センサー計測・任意 PawnIO
│   ├── assets/
│   │   └── hero-banner.jpg          # ヒーロービジュアル
│   └── screenshots/                 # ネイティブ Direct2D 画面スクリーンショット
├── scripts/
│   ├── install_aura_studio.ps1      # %LOCALAPPDATA%\Programs\AuraStudio 導入＆ショートカット作成
│   └── switch_from_asus.ps1         # 元に戻せる ASUS サービス・タスク切替スクリプト
├── src/
│   ├── main.rs                      # Windows GUI エントリポイント（コンソール非表示）
│   ├── lib.rs                       # ルート App、トレイ連携、カスタムグローバルホットキー、中央表示ウィンドウ、多重起動復帰
│   ├── store.rs                     # リアクティブ AppStore（26 シグナル）、試写サンドボックス、プリセット復元/改名、文字サイズ倍率、非同期更新
│   ├── i18n.rs                      # 4 言語ローカライズ（EN / 简中 / 繁中 / 日本語）と OS 言語判定
│   ├── tray_win32.rs                # 専用 Win32 トレイスレッド、動的ホットキー表示、プリセットメニュー、復帰・USB 再接続監視
│   ├── hal/                         # ASUS Aura USB HID、NVIDIA NVAPI I2C、仮想デモコントローラ
│   ├── engine/                      # 30 FPS エンジン、14 モード、Gamma 2.2 LUT、128 プリセット、競合検出
│   ├── telemetry/                   # NVML/ADL2/DXGI、CPU/メモリ、HWiNFO64 SM2、LHM WMI、ASUS BIOS Q-Fan WMI、WASAPI、任意 PawnIO（10 点 SmartFan IV 含む）
│   └── ui/                          # フレームレスタイトルバー、折りたたみサイドバー、純 Rust 3D オービットケース（preview + preview_3d）、5 画面（独立 About 含む）
├── build.rs                         # Windows アイコン＆PE バージョン埋め込み
├── Cargo.toml                       # Rust 2024 パッケージ定義
├── LICENSE                          # MIT + NO CLAUDE ライセンス（MITNC-1.0）
├── README.md                        # 英語 README（デフォルト）
├── README.zh-CN.md                  # 簡体字中国語 README
├── README.zh-TW.md                  # 繁体字中国語 README
├── README.ja.md                     # 日本語 README
├── AGENTS.md                        # 開発者・AI エージェント向けエンジニアリングリファレンス
└── CLAUDE.md                        # エージェント用ポインタ（@AGENTS.md）
```

---

## ライセンス

Aura Studio は **[MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)**（`LicenseRef-MITNC-1.0`）のもとで公開されています。詳細は [`LICENSE`](LICENSE) をご覧ください。

---

<div align="center">
  <sub>Built with <strong>Rust + Direct2D</strong> · デフォルト純粋ユーザーモード · 公式署名 PawnIO 任意オプトイン · MITNC-1.0</sub>
</div>
