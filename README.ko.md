<p align="center">
  <img src="assets/icon.png" width="112" alt="Lenovo Toolkit 아이콘">
</p>

<h1 align="center">Lenovo Toolkit</h1>

<p align="center"><b>Lenovo 노트북을 위한 작은 Windows 앱.</b></p>

<p align="center">
  전원 모드, 팬, 배터리, 조명, Fn 키를 트레이에 머무는 가벼운 창 하나에 모았습니다.<br>
  무료 오픈 소스이며 Rust로 만들었습니다.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/lenovo-toolkit/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/lenovo-toolkit?label=%EC%B5%9C%EC%8B%A0%20%EB%B2%84%EC%A0%84" alt="최신 버전" valign="middle"></a></p>

> Lenovo와 관련 없는 비공식 프로젝트입니다. 노트북 펌웨어의 설정을 바꾸므로 사용에 따른 책임은 본인에게 있습니다. 이 저장소의 [Releases](https://github.com/erikpuw/lenovo-toolkit/releases)에서만 내려받으세요.

## 기능

| 기능 | 설명 |
|---|---|
| 전원 모드 | 저소음, 균형, 성능, 익스트림, 사용자 지정 사이를 전환합니다. 쓸 수 있는 모드는 기종마다 다릅니다. Fn+Q도 그대로 됩니다. 성능, 익스트림, 사용자 지정은 전원을 연결해야 합니다. |
| 사용자 지정 모드 | 전력 제한을 직접 정합니다. 위험한 값이면 앱이 경고하고, 언제든 Lenovo 기본값으로 되돌릴 수 있습니다. |
| 팬과 센서 | 온도, 팬 속도, CPU·GPU·메모리 사용률을 봅니다. |
| 배터리 | 고속으로 충전하거나 80%에서 멈춰 배터리를 보호합니다. 야간 충전, USB 상시 충전, 최근 60분 그래프도 있습니다. |
| 그래픽과 디스플레이 | GPU 작동 모드와 주사율을 바꾸고, 필요 없을 때는 외장 GPU를 끕니다. Fn+R로 주사율을 차례로 바꿉니다. |
| 키와 조명 | 키보드, 로고, 포트 조명을 조절하고 터치패드, Fn 키, Windows 키를 잠급니다. Fn+F4는 마이크 음소거, Fn+F9는 앱 열기입니다. |
| 알림 | 전원 모드, 마이크, 터치패드 등을 바꾸면 짧은 메시지가 나타납니다. 종류별로 끌 수 있고 전체 화면 게임은 가리지 않습니다. |
| Lenovo 소프트웨어 | Vantage, Legion Zone, Legion Space를 제거하지 않고 끕니다. |
| 트레이 | 아이콘에 마우스를 올리면 상태가 보이고, 오른쪽 클릭하면 전원 모드를 바꿀 수 있습니다. Windows를 시작할 때 숨겨진 상태로 실행할 수도 있습니다. |
| 언어 | 한국어, 영어, 베트남어, 중국어 간체, 일본어, 태국어. 설정 > 앱 동작 > 언어에서 바꾸고, 설치 프로그램에서는 오른쪽 위에서 고릅니다. |

## 지원 기종

| 분류 | 제품군 | 쓸 수 있는 기능 |
|---|---|---|
| 게이밍 | Legion, LOQ, IdeaPad Gaming | 기종이 지원하는 모든 기능. |
| 일반 | ThinkBook, IdeaPad, Slim, Yoga, XiaoXin, Motobook, Lenovo V | 냉각 모드, 배터리 충전 모드, USB 상시 충전, 키보드 백라이트, Fn 잠금, 주사율. |
| ThinkPad | ThinkPad (T, X, P, L, E, Z, X1) | Windows 전원 모드, 배터리 충전 한도, 주사율, 시스템 정보. |

기종이 지원하지 않는 항목은 표시되지 않습니다.

## 스크린샷

| | |
|---|---|
| ![홈](assets/screenshots/home.jpg)<br>**홈**: 센서, 전원 모드, 배터리, 그래픽 | ![배터리](assets/screenshots/battery-en.png)<br>**배터리**: 60분 그래프, 전력, 온도, 용량 |
| ![설정](assets/screenshots/settings.png)<br>**설정**: 언어, Windows 시작 시 실행, 트레이로 최소화 | ![장치 정보](assets/screenshots/about.jpg)<br>**장치 정보**: 모델, 저장소, 배터리, 네트워크 |

## 설치

1. Lenovo Toolkit이 실행 중이면 트레이 아이콘을 오른쪽 클릭하고 종료를 선택하세요.
2. [최신 버전](https://github.com/erikpuw/lenovo-toolkit/releases/latest)에서 `lenovo-toolkit-setup-v<ver>-x64.exe`(약 6.4MB)를 받아 실행하세요.
3. 앱이 Lenovo 드라이버와 통신하므로 Windows가 관리자 권한을 요청합니다. 예를 선택하세요.

앱에 아직 코드 서명이 없어서 처음 실행할 때 SmartScreen이 "Windows의 PC 보호"를 표시할 수 있습니다. 추가 정보를 클릭한 다음 실행을 누르세요.

## 명령줄(선택 사항)

`lenovo-toolkit-cli`도 함께 설치됩니다. 몇 가지 예:

```
lenovo-toolkit-cli battery set conservation
lenovo-toolkit-cli power set balance
lenovo-toolkit-cli fan sensors
```

인수 없이 실행하면 모든 명령이 나옵니다. 일부 명령은 관리자 터미널에서 실행해야 합니다.

## 빌드

Windows x64, 최신 안정 버전 Rust, Windows SDK가 필요합니다.

```
cargo test --workspace

# 설치 프로그램을 dist/에 만들기
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## 크레딧과 라이선스

아이디어와 Lenovo 하드웨어를 다루는 방식은 Bartosz Cichecki의 [LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit), 그리고 [LenovoLegionToolkit-Team](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit)이 관리하는 버전에서 왔습니다. 제작자분들께 감사드립니다. 이 버전은 erikpuw가 Rust로 다시 만들었으며 매크로, 자동화, 키별 RGB 등 많은 기능을 뺐습니다.

[GNU GPL v3.0](LICENSE)으로 배포됩니다.
