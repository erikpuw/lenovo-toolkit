<p align="center">
  <img src="assets/icon.png" width="112" alt="Lenovo Toolkit のアイコン">
</p>

<h1 align="center">Lenovo Toolkit</h1>

<p align="center"><b>Lenovo ノート PC 向けの小さな Windows アプリ。</b></p>

<p align="center">
  電源モード、ファン、バッテリー、ライト、Fn キーを、トレイに常駐する軽いウィンドウにまとめました。<br>
  無料のオープンソースで、Rust で書かれています。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/lenovo-toolkit/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/lenovo-toolkit?label=%E6%9C%80%E6%96%B0%E7%89%88" alt="最新版" valign="middle"></a></p>

> これは非公式のプロジェクトで、Lenovo とは関係ありません。PC のファームウェアの設定を変更するため、自己責任でお使いください。ダウンロードはこのリポジトリの [Releases](https://github.com/erikpuw/lenovo-toolkit/releases) からのみ行ってください。

## 機能

| 機能 | できること |
|---|---|
| 電源モード | 静音、バランス、パフォーマンス、エクストリーム、カスタムを切り替えます。使えるモードは機種によって異なります。Fn+Q もそのまま使えます。パフォーマンス、エクストリーム、カスタムには電源接続が必要です。 |
| カスタムモード | 電力制限を自分で設定できます。危険な値には警告が出ます。Lenovo の既定値にはいつでも戻せます。 |
| ファンとセンサー | 温度、ファンの回転数、CPU・GPU・メモリの使用率を確認できます。 |
| バッテリー | 急速充電のほか、80% で充電を止めてバッテリーを保護できます。夜間充電、USB 常時給電、過去 60 分のグラフもあります。 |
| グラフィックスとディスプレイ | GPU の動作モードとリフレッシュレートを変更し、不要なときは専用 GPU を停止できます。Fn+R でリフレッシュレートを順に切り替えます。 |
| キーとライト | キーボード、ロゴ、ポートのライトを調整し、タッチパッド、Fn キー、Windows キーをロックできます。Fn+F4 でマイクをミュート、Fn+F9 でアプリを開きます。 |
| 通知 | 電源モードやマイク、タッチパッドなどを切り替えると短いメッセージが出ます。種類ごとにオフにでき、全画面のゲームには重なりません。 |
| Lenovo のソフトウェア | Vantage、Legion Zone、Legion Space をアンインストールせずに無効にできます。 |
| トレイ | アイコンにマウスを乗せると状態を確認でき、右クリックで電源モードを変更できます。Windows と同時に、隠れた状態で起動することもできます。 |
| 言語 | 日本語、英語、ベトナム語、簡体字中国語、韓国語、タイ語。設定 > アプリの動作 > 言語 で切り替えます。インストーラーでは右上で選べます。 |

## 対応機種

| 分類 | シリーズ | 使える機能 |
|---|---|---|
| ゲーミング | Legion, LOQ, IdeaPad Gaming | 機種が対応するすべての機能。 |
| 一般向け | ThinkBook, IdeaPad, Slim, Yoga, XiaoXin, Motobook, Lenovo V | 冷却モード、バッテリーの充電モード、USB 常時給電、キーボードバックライト、Fn ロック、リフレッシュレート。 |
| ThinkPad | ThinkPad (T, X, P, L, E, Z, X1) | Windows の電源モード、充電の上限、リフレッシュレート、システム情報。 |

お使いの機種が対応していない項目は表示されません。

## スクリーンショット

| | |
|---|---|
| ![ホーム](assets/screenshots/home.jpg)<br>**ホーム**：センサー、電源モード、バッテリー、グラフィックス | ![バッテリー](assets/screenshots/battery-en.png)<br>**バッテリー**：60 分のグラフ、電力、温度、容量 |
| ![設定](assets/screenshots/settings.png)<br>**設定**：言語、Windows と同時に起動、トレイに最小化 | ![デバイスについて](assets/screenshots/about.jpg)<br>**デバイスについて**：モデル、ストレージ、バッテリー、ネットワーク |

## インストール

1. Lenovo Toolkit が起動中の場合は、トレイアイコンを右クリックして「終了」を選びます。
2. [最新版](https://github.com/erikpuw/lenovo-toolkit/releases/latest)から `lenovo-toolkit-setup-v<ver>-x64.exe`（約 6.4 MB）をダウンロードして実行します。
3. Lenovo のドライバーとやり取りするため、Windows が管理者権限を求めます。「はい」を選んでください。

アプリにはまだコード署名がないため、初回は SmartScreen に「Windows によって PC が保護されました」と表示されることがあります。「詳細情報」をクリックし、「実行」を選んでください。

## コマンドライン（任意）

`lenovo-toolkit-cli` も一緒にインストールされます。使用例：

```
lenovo-toolkit-cli battery set conservation
lenovo-toolkit-cli power set balance
lenovo-toolkit-cli fan sensors
```

引数なしで実行すると、すべてのコマンドが表示されます。管理者のターミナルが必要なコマンドもあります。

## ビルド

Windows x64、新しめの安定版 Rust、Windows SDK が必要です。

```
cargo test --workspace

# インストーラーを dist/ に作成
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## クレジットとライセンス

アイデアと Lenovo のハードウェアを扱う方法は、Bartosz Cichecki 氏の [LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit) と、[LenovoLegionToolkit-Team](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit) が保守している版に基づいています。作者の皆さんに感謝します。この版は erikpuw が Rust で書き直したもので、マクロ、自動化、キーごとの RGB など多くの機能を省いています。

[GNU GPL v3.0](LICENSE) で公開しています。
