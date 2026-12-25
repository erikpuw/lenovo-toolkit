#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Giao diện Slint gọn nhẹ kèm System Tray Win32 và chống phình RAM.
//! - Một luồng worker duy nhất sở hữu kết nối WMI được tái sử dụng (`Option<Wmi>`).
//! - Khi cửa sổ ẩn dưới System Tray (`--minimized` hoặc đóng/thu nhỏ), worker tạm dừng hoàn toàn
//!   việc đọc cảm biến và cập nhật UI, đồng thời gọi `EmptyWorkingSet` để thu hồi RAM.
//! - Khi mở cửa sổ: chỉ đọc chi tiết pin (`battery::detail`) khi đang ở tab Battery (`page == 1`).


use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use lenovo_toolkit_core::audio;
use lenovo_toolkit_core::autorun::{self, AutorunState};
use lenovo_toolkit_core::battery::{self, BatteryDetail, BatteryState, RateTracker};
use lenovo_toolkit_core::compat::{self, DeviceClass, GodModePlatform, MachineInfo};
use lenovo_toolkit_core::custom::{self, Editor};
use lenovo_toolkit_core::disabler::{self, Software, Status};
use lenovo_toolkit_core::display;
use lenovo_toolkit_core::driver::Device;
use lenovo_toolkit_core::events::{EventListener, Source, SpecialKey, UtilityEventListener};
use lenovo_toolkit_core::keys::{Key, KeyListener};
use lenovo_toolkit_core::fan::{self, Profile};
use lenovo_toolkit_core::gamezone::{self, Feature};
use lenovo_toolkit_core::its::{self, ItsMode};
use lenovo_toolkit_core::lighting::{self, Light};
use lenovo_toolkit_core::power::{self, AdapterStatus, PowerMode, WinPowerMode};
use lenovo_toolkit_core::lang::Lang;
use lenovo_toolkit_core::settings::{self, PowerSyncMode};
use lenovo_toolkit_core::sysstat::{self, CpuMeter};
use lenovo_toolkit_core::threshold::{self, ChargeThreshold};
use lenovo_toolkit_core::wmi_util::Wmi;
use lenovo_toolkit_core::{ai, energy};
use lenovo_toolkit::{
    DASH, autorun_label_tr, autorun_options, battery_label_tr, battery_options,
    battery_status_line, build_battery_rows, chart_summary, custom_cap_tr, explain, hybrid_label_tr,
    its_label_tr, kbd_label_tr, kbd_options_tr, parse_autorun_label, parse_battery_label,
    parse_hybrid_label, parse_its_label, parse_kbd_label, parse_power_label,
    parse_powersync_label, parse_usb_label, parse_win_power_label, percent, power_label_tr,
    powersync_label_tr, powersync_options, ram_text, rpm, split_unit, temp, usb_label_tr, usb_options,
    win_power_label_tr, win_power_options,
};
use slint::{CloseRequestResponse, ComponentHandle, ModelRc, VecModel};
use lenovo_toolkit::history::{BatteryHistory, Chart};
use lenovo_toolkit::tray::{self, TrayEvent};

slint::include_modules!();

const POLL: Duration = Duration::from_secs(2);
const IDLE_POLL: Duration = Duration::from_secs(10);
/// Số vòng poll giữa hai lần đọc lại điều khiển / kiểm tra AI Engine (10 giây).
const ITEMS_EVERY: u32 = 5;

enum Cmd {
    Combo(String, String),
    Toggle(String, bool),
    Ai(bool),
    CustomSelect(String),
    CustomTune(i32, i32),
    CustomFan(bool),
    CustomApply,
    CustomReset,
    /// Mở cửa sổ Custom: nạp lại cấu hình đã lưu, bỏ các thay đổi chưa áp dụng.
    CustomReload,
    /// Mở cửa sổ "Về thiết bị của bạn" khi bấm vào tên máy ở góc phải trên.
    DeviceInfoOpen,
    /// Người dùng chuyển tab (0 = Dashboard, 1 = Battery, 2 = Settings).
    SetPage(i32),
    /// Hiện hoặc ẩn cửa sổ xuống System Tray.
    SetVisible(bool),
    /// Đặt nhanh chế độ nguồn từ menu chuột phải ở System Tray.
    QuickPower(PowerMode),
    /// Tổ hợp `Fn+R`: chuyển đổi giữa các mức tần số quét không bị loại trừ.
    CycleRefreshRate,
    /// Rê chuột vào biểu tượng khay: đọc nhanh số liệu cho tooltip (không đi qua `apply`).
    Tooltip,
    /// Có sự kiện từ firmware (Fn+Q...) hoặc cần đọc lại ngay.
    Refresh,
}

// ---- Mô hình dữ liệu gửi sang UI (Send, chuyển thành kiểu Slint trong luồng UI) ----

struct DeviceInfoSnap {
    header: String,
    os: String,
    serial: String,
    serial_masked: String,
    model: String,
    mtm: String,
    bios: String,
    series: String,
    generation: String,
    power_modes: String,
    capabilities: String,
    cpu_name: String,
    cpu_sub: String,
    gpus: Vec<(String, String, String)>,
    rams: Vec<(String, String, String)>,
    mb_name: String,
    mb_vendor: String,
    drives: Vec<(String, String, String, f32)>,
    displays: Vec<(String, String, String)>,
    bat_charge: String,
    bat_health: String,
    bat_health_frac: f32,
    bat_design: String,
    bat_full: String,
    bat_cycles: String,
    bat_date: String,
    nets: Vec<(String, String, String)>,
}

#[derive(Clone)]
struct ItemSnap {
    id: String,
    icon: &'static str,
    title: String,
    message: String,
    hint: &'static str,
    kind: i32,
    options: Vec<String>,
    value: String,
    on: bool,
}

struct TuneSnap {
    id: i32,
    title: &'static str,
    description: &'static str,
    warning: &'static str,
    value_text: String,
    can_dec: bool,
    can_inc: bool,
    changed: bool,
}

struct CustomSnap {
    rows: Vec<TuneSnap>,
    locked: bool,
    active: String,
    fan_on: bool,
    note: String,
}

struct RowSnap {
    label: &'static str,
    value: String,
    fraction: f32,
}

struct SectionSnap {
    title: &'static str,
    subtitle: String,
    rows: Vec<RowSnap>,
}

#[derive(Default)]
struct Snapshot {
    lang: Lang,
    model: String,
    status: String,
    /// Thông báo thiết bị không được hỗ trợ (rỗng với thiết bị gaming).
    notice: String,
    ai_enabled: bool,
    sensor_sections: Vec<SectionSnap>,
    /// Power, Graphics, Display, Other; `None` nếu chưa đọc lại ở vòng này.
    groups: Option<[Vec<ItemSnap>; 4]>,
    /// Trang Settings: App Behavior, Power, Smart Keys, Software Control, Notifications.
    settings_items: Option<[Vec<ItemSnap>; 6]>,
    custom: Option<CustomSnap>,
    device_info: Option<DeviceInfoSnap>,
    battery_percent: String,
    battery_status: String,
    battery_warning: String,
    battery_rows: Option<BatteryRows>,
    /// Độ bền pin (0..1) và biểu đồ 60 phút; chỉ có khi `battery_rows` có (trang Pin đọc được driver).
    battery_health: f32,
    battery_chart: Option<Chart>,
}

#[derive(Default, Clone, Copy)]
struct Support {
    night: bool,
    usb: bool,
    logo: bool,
    ports: bool,
    touchpad: bool,
    fnlock: bool,
    winkey: bool,
    overdrive: bool,
    gpu_oc: bool,
    godmode_fnq: bool,
    its: bool,
    battery_mode: bool,
    charge_threshold: bool,
    kbd_max: u32,
}

impl Support {
    /// Cờ tính năng ở bit 0..12, `kbd_max` ở bit 16 trở lên.
    fn to_mask(self) -> u32 {
        let flags = [
            self.night,
            self.usb,
            self.logo,
            self.ports,
            self.touchpad,
            self.fnlock,
            self.winkey,
            self.overdrive,
            self.gpu_oc,
            self.godmode_fnq,
            self.its,
            self.battery_mode,
            self.charge_threshold,
        ];
        flags.iter().enumerate().fold(self.kbd_max << 16, |m, (i, on)| m | (u32::from(*on) << i))
    }

    fn from_mask(m: u32) -> Self {
        let bit = |i: u32| (m >> i) & 1 == 1;
        Self {
            night: bit(0),
            usb: bit(1),
            logo: bit(2),
            ports: bit(3),
            touchpad: bit(4),
            fnlock: bit(5),
            winkey: bit(6),
            overdrive: bit(7),
            gpu_oc: bit(8),
            godmode_fnq: bit(9),
            its: bit(10),
            battery_mode: bit(11),
            charge_threshold: bit(12),
            kbd_max: m >> 16,
        }
    }

    /// Bố cục tạm khi chưa dò phần cứng: danh sách của lần chạy trước, lần đầu thì hiện đủ mọi thẻ.
    fn placeholder() -> Self {
        settings::layout_cache().map_or_else(|| Self::from_mask(0x0002_0BFF), Self::from_mask)
    }
}

fn fraction(value: i32, max: i32) -> f32 {
    if value < 0 || max <= 0 { 0.0 } else { (value as f32 / max as f32).clamp(0.0, 1.0) }
}

fn detect_support(wmi: Option<&Wmi>, dev: Option<&Device>, info: Option<&MachineInfo>) -> Support {
    let mut s = Support::default();
    let is_gaming = info.is_none_or(|i| i.class() == DeviceClass::Gaming);
    if let Some(d) = dev {
        s.battery_mode = battery::get(d).is_ok();
        s.its = its::is_supported(d);
        s.night = energy::night_charge_get(d).is_ok();
        s.usb = energy::usb_get(d).is_ok();
        s.fnlock = energy::fn_lock_get(d).is_ok();
        s.kbd_max = energy::kbd_max_level(d).unwrap_or(0);
    }
    s.charge_threshold = threshold::get().is_ok() && threshold::open().is_ok();
    let lighting_excluded = info.is_some_and(|i| i.properties.is_excluded_from_lenovo_lighting);
    let logo_excluded = info.is_some_and(|i| i.properties.is_excluded_from_panel_logo_lenovo_lighting);
    if is_gaming && let Some(w) = wmi {
        s.ports = !lighting_excluded && lighting::is_supported(w, Light::Ports).unwrap_or(false);
        s.logo = !lighting_excluded && !logo_excluded && lighting::is_supported(w, Light::Logo).unwrap_or(false);
        s.touchpad = gamezone::is_supported_with(w, Feature::TouchpadLock).unwrap_or(false);
        s.winkey = gamezone::is_supported_with(w, Feature::WinKey).unwrap_or(false);
        s.overdrive = gamezone::is_supported_with(w, Feature::OverDrive).unwrap_or(false)
            && info.is_none_or(|i| compat::is_overdrive_supported(i.series, i.generation));
        s.gpu_oc = gamezone::gpu_oc_supported(w);
        s.godmode_fnq = power::god_mode_fnq_get(w).is_ok();
    }
    s
}

/// Thẻ có nút bấm (kind 3): `label` là chữ trên nút, `enabled` là bấm được. Bấm thì gửi `toggle(id, true)`.
fn button(
    id: impl Into<String>,
    icon: &'static str,
    title: impl Into<String>,
    message: impl Into<String>,
    label: impl Into<String>,
    enabled: bool,
) -> ItemSnap {
    ItemSnap {
        id: id.into(),
        icon,
        title: title.into(),
        message: message.into(),
        hint: "",
        kind: 3,
        options: Vec::new(),
        value: label.into(),
        on: enabled,
    }
}

/// Thẻ chỉ hiện chữ (kind 4), dùng cho mục Thông tin.
fn info(id: &str, icon: &'static str, title: impl Into<String>, message: impl Into<String>, value: impl Into<String>) -> ItemSnap {
    ItemSnap {
        id: id.into(),
        icon,
        title: title.into(),
        message: message.into(),
        hint: "",
        kind: 4,
        options: Vec::new(),
        value: value.into(),
        on: false,
    }
}

/// Mục Thông tin trong Cài đặt: phiên bản, người viết lại bằng Rust, mã nguồn và ghi công tác giả gốc.
fn build_about(lang: Lang) -> Vec<ItemSnap> {
    vec![
        info(
            "about-app",
            "\u{E946}",
            lenovo_toolkit::APP_NAME,
            lang.pick([
                "Viết lại bằng Rust bởi erikpuw.",
                "Rewritten in Rust by erikpuw.",
                "由 erikpuw 使用 Rust 重写。",
                "erikpuw가 Rust로 다시 작성했습니다.",
                "erikpuw が Rust で書き直しました。",
                "เขียนใหม่ด้วย Rust โดย erikpuw",
            ]),
            format!("v{}", lenovo_toolkit::APP_VERSION),
        ),
        info(
            "about-source",
            "\u{E943}",
            lang.pick(["Mã nguồn", "Source code", "源代码", "소스 코드", "ソースコード", "ซอร์สโค้ด"]),
            "github.com/erikpuw/lenovo-toolkit",
            "GPL-3.0",
        ),
        info(
            "about-credits",
            "\u{E734}",
            lang.pick([
                "Dựa trên LenovoLegionToolkit",
                "Based on LenovoLegionToolkit",
                "基于 LenovoLegionToolkit",
                "LenovoLegionToolkit 기반",
                "LenovoLegionToolkit をベースにしています",
                "พัฒนาต่อจาก LenovoLegionToolkit",
            ]),
            lang.pick([
                "Do Bartosz Cichecki tạo ra và nhóm LenovoLegionToolkit-Team tiếp tục phát triển, cả hai theo GPL-3.0. Xin cảm ơn các tác giả.",
                "Created by Bartosz Cichecki and developed further by the LenovoLegionToolkit-Team, both under GPL-3.0. Thanks to the authors.",
                "由 Bartosz Cichecki 创建，并由 LenovoLegionToolkit-Team 继续开发，均采用 GPL-3.0 许可。感谢各位作者。",
                "Bartosz Cichecki가 만들고 LenovoLegionToolkit-Team이 이어서 개발하고 있으며, 둘 다 GPL-3.0입니다. 제작자분들께 감사드립니다.",
                "Bartosz Cichecki が作成し、LenovoLegionToolkit-Team が開発を続けています。どちらも GPL-3.0 です。作者の皆さんに感謝します。",
                "สร้างโดย Bartosz Cichecki และพัฒนาต่อโดย LenovoLegionToolkit-Team ทั้งคู่ใช้สัญญาอนุญาต GPL-3.0 ขอขอบคุณผู้พัฒนาทุกท่าน",
            ]),
            "",
        ),
        info(
            "about-notice",
            "\u{E7BA}",
            lang.pick(["Không chính thức", "Unofficial", "非官方应用", "비공식 앱", "非公式アプリ", "แอปไม่เป็นทางการ"]),
            lang.pick([
                "Không liên kết với Lenovo. Ứng dụng ghi xuống firmware, hãy tự chịu rủi ro khi dùng.",
                "Not affiliated with Lenovo. The app writes to firmware, use it at your own risk.",
                "与 Lenovo 无关。本应用会写入固件，使用风险自负。",
                "Lenovo와 관련이 없습니다. 이 앱은 펌웨어에 값을 쓰므로 사용에 따른 책임은 본인에게 있습니다.",
                "Lenovo とは関係ありません。ファームウェアに書き込むため、自己責任でご使用ください。",
                "ไม่เกี่ยวข้องกับ Lenovo แอปนี้เขียนค่าลงเฟิร์มแวร์ โปรดใช้โดยยอมรับความเสี่ยงเอง",
            ]),
            "",
        ),
    ]
}

fn toggle(id: impl Into<String>, icon: &'static str, title: impl Into<String>, message: impl Into<String>, on: bool) -> ItemSnap {
    ItemSnap {
        id: id.into(),
        icon,
        title: title.into(),
        message: message.into(),
        hint: "",
        kind: 1,
        options: Vec::new(),
        value: String::new(),
        on,
    }
}

fn combo(
    id: impl Into<String>,
    icon: &'static str,
    title: impl Into<String>,
    message: impl Into<String>,
    options: Vec<String>,
    value: String,
) -> ItemSnap {
    ItemSnap {
        id: id.into(),
        icon,
        title: title.into(),
        message: message.into(),
        hint: "",
        kind: 0,
        options,
        value,
        on: false,
    }
}

/// Hiện thông báo phím nếu công tắc "Thông báo phím" đang bật.
fn notify(toast: tray::Toast) {
    if settings::flag(settings::NOTIFY_ALL, true) && settings::flag(toast.flag, true) {
        tray::show_toast(toast);
    }
}

/// Trang Settings: App Behavior, Power, Smart Keys (Fn+R / Fn+F9), và Software Control.
#[allow(clippy::too_many_arguments)]
fn build_settings(
    lang: Lang,
    wmi: Option<&Wmi>,
    sup: &Support,
    autorun: AutorunState,
    min_to_tray: bool,
    min_on_close: bool,
    vantage: Option<Status>,
    legion_zone: Option<Status>,
    legion_space: Option<Status>,
    hotkeys: Option<Status>,
) -> [Vec<ItemSnap>; 6] {
    let app = vec![
        combo(
            "lang",
            "\u{F2B7}",
            lang.pick(["Ngôn ngữ", "Language", "语言", "언어", "言語", "ภาษา"]),
            lang.pick([
                "Chọn ngôn ngữ hiển thị của giao diện.",
                "Choose interface display language.",
                "选择界面显示语言。",
                "화면에 표시할 언어를 선택합니다.",
                "画面の表示言語を選択します。",
                "เลือกภาษาที่แสดงในแอป",
            ]),
            Lang::ALL.map(|l| l.name().to_string()).to_vec(),
            lang.name().to_string(),
        ),
        combo(
            "autorun",
            "\u{E768}",
            lang.pick([
                "Khởi động cùng Windows",
                "Autorun",
                "开机启动",
                "Windows 시작 시 실행",
                "Windows と同時に起動",
                "เริ่มพร้อม Windows",
            ]),
            lang.pick([
                "Tự động chạy ẩn dưới khay hệ thống khi đăng nhập Windows.",
                "Start hidden in the system tray when you log in to Windows.",
                "登录 Windows 时自动启动并隐藏到系统托盘。",
                "Windows에 로그인하면 시스템 트레이에 숨겨진 상태로 시작합니다.",
                "Windows にサインインすると、システムトレイに隠れた状態で起動します。",
                "เริ่มแบบซ่อนในถาดระบบเมื่อลงชื่อเข้าใช้ Windows",
            ]),
            autorun_options(lang),
            autorun_label_tr(autorun, lang).to_string(),
        ),
        toggle(
            "min-to-tray",
            "\u{E740}",
            lang.pick([
                "Thu nhỏ xuống khay hệ thống",
                "Minimize to tray",
                "最小化到托盘",
                "트레이로 최소화",
                "トレイに最小化",
                "ย่อลงถาดระบบ",
            ]),
            lang.pick([
                "Ẩn cửa sổ xuống khay hệ thống và giải phóng RAM khi bấm thu nhỏ.",
                "Hide the window to the system tray and reclaim memory when minimized.",
                "最小化时将窗口隐藏到系统托盘并释放内存。",
                "최소화하면 창을 시스템 트레이에 숨기고 메모리를 비웁니다.",
                "最小化するとウィンドウをシステムトレイに隠し、メモリを解放します。",
                "เมื่อย่อหน้าต่าง จะซ่อนลงถาดระบบและคืนหน่วยความจำ",
            ]),
            min_to_tray,
        ),
        toggle(
            "min-on-close",
            "\u{E8BB}",
            lang.pick([
                "Ẩn xuống khay khi đóng (X)",
                "Minimize on close",
                "关闭时最小化",
                "닫을 때 트레이로 숨기기",
                "閉じるときにトレイへ隠す",
                "ซ่อนลงถาดระบบเมื่อปิด",
            ]),
            lang.pick([
                "Tiếp tục chạy ngầm dưới khay hệ thống khi bấm nút đóng cửa sổ (X).",
                "Keep running in the system tray when clicking the window close (X) button.",
                "点击窗口关闭 (X) 按钮后继续在系统托盘中运行。",
                "창 닫기(X) 버튼을 눌러도 시스템 트레이에서 계속 실행합니다.",
                "閉じる (X) ボタンを押してもシステムトレイで動作を続けます。",
                "ทำงานต่อในถาดระบบเมื่อกดปุ่มปิดหน้าต่าง (X)",
            ]),
            min_on_close,
        ),
    ];

    // Mục "Thông báo" riêng: công tắc chung rồi từng loại (icon trùng với icon hiện trong thông báo).
    let notify_toggle = |id: &str, icon: &'static str, title: &'static str, message: &'static str, flag: &str| {
        toggle(id, icon, title, message, settings::flag(flag, true))
    };
    let notify_items = vec![
        notify_toggle(
            "notify-all",
            "\u{EA8F}",
            lang.pick(["Thông báo phím", "Key notifications", "按键通知", "키 알림", "キー通知", "การแจ้งเตือนปุ่ม"]),
            lang.pick([
                "Hiện thông báo ngắn trên màn hình khi bấm các phím bên dưới. Tự ẩn khi game toàn màn hình.",
                "Show a short on-screen message when you press these keys. Hidden while a game is fullscreen.",
                "按下以下按键时在屏幕上显示简短提示。游戏全屏时不显示。",
                "아래 키를 누르면 화면에 짧은 알림을 표시합니다. 전체 화면 게임 중에는 표시하지 않습니다.",
                "以下のキーを押すと画面に短い通知を表示します。ゲームの全画面表示中は表示しません。",
                "แสดงข้อความสั้น ๆ บนหน้าจอเมื่อกดปุ่มด้านล่าง และซ่อนไว้ขณะเล่นเกมเต็มจอ",
            ]),
            settings::NOTIFY_ALL,
        ),
        notify_toggle(
            "notify-power",
            "\u{E945}",
            lang.pick(["Chế độ nguồn", "Power mode", "电源模式", "전원 모드", "電源モード", "โหมดพลังงาน"]),
            lang.pick([
                "Khi bấm Fn+Q hoặc đổi chế độ nguồn.",
                "Fn+Q and power mode changes.",
                "按 Fn+Q 或切换电源模式时。",
                "Fn+Q를 누르거나 전원 모드가 바뀔 때 표시합니다.",
                "Fn+Q を押したときや電源モードが変わったとき。",
                "เมื่อกด Fn+Q หรือเปลี่ยนโหมดพลังงาน",
            ]),
            settings::NOTIFY_POWER,
        ),
        notify_toggle(
            "notify-fnlock",
            "\u{E765}",
            lang.pick([
                "Fn Lock / Camera",
                "Fn Lock / Camera",
                "Fn Lock / 摄像头",
                "Fn Lock / 카메라",
                "Fn Lock / カメラ",
                "Fn Lock / กล้อง",
            ]),
            lang.pick([
                "Trạng thái Fn Lock và công tắc camera.",
                "Fn Lock and camera switch state.",
                "Fn Lock 和摄像头开关状态。",
                "Fn Lock 및 카메라 스위치 상태입니다.",
                "Fn Lock とカメラスイッチの状態。",
                "สถานะ Fn Lock และสวิตช์กล้อง",
            ]),
            settings::NOTIFY_FNLOCK,
        ),
        notify_toggle(
            "notify-mic",
            "\u{E720}",
            lang.pick(["Micro", "Microphone", "麦克风", "마이크", "マイク", "ไมโครโฟน"]),
            lang.pick([
                "Khi bấm Fn+F4 tắt/bật mic.",
                "Fn+F4 microphone mute.",
                "按 Fn+F4 开关麦克风时。",
                "Fn+F4로 마이크를 끄거나 켤 때 표시합니다.",
                "Fn+F4 でマイクをオン・オフしたとき。",
                "เมื่อกด Fn+F4 ปิดหรือเปิดไมโครโฟน",
            ]),
            settings::NOTIFY_MIC,
        ),
        notify_toggle(
            "notify-touchpad",
            "\u{EFA5}",
            lang.pick(["Touchpad", "Touchpad", "触摸板", "터치패드", "タッチパッド", "ทัชแพด"]),
            lang.pick([
                "Khi bấm Fn+F10 khóa touchpad.",
                "Fn+F10 touchpad lock.",
                "按 Fn+F10 锁定触摸板时。",
                "Fn+F10으로 터치패드를 잠글 때 표시합니다.",
                "Fn+F10 でタッチパッドをロックしたとき。",
                "เมื่อกด Fn+F10 ล็อกทัชแพด",
            ]),
            settings::NOTIFY_TOUCHPAD,
        ),
        notify_toggle(
            "notify-backlight",
            "\u{E706}",
            lang.pick(["Đèn bàn phím", "Keyboard backlight", "键盘背光", "키보드 백라이트", "キーボードバックライト", "ไฟคีย์บอร์ด"]),
            lang.pick([
                "Khi bấm Fn+Space đổi mức đèn.",
                "Fn+Space backlight level.",
                "按 Fn+空格键切换背光亮度时。",
                "Fn+Space로 백라이트 밝기를 바꿀 때 표시합니다.",
                "Fn+Space でバックライトの明るさを変えたとき。",
                "เมื่อกด Fn+Space เปลี่ยนระดับไฟ",
            ]),
            settings::NOTIFY_BACKLIGHT,
        ),
    ];

    let mut power_settings = Vec::new();
    if sup.godmode_fnq
        && let Some(w) = wmi
    {
        power_settings.push(toggle(
            "godmode-fnq",
            "\u{EC4A}",
            lang.pick([
                "Chuyển sang Custom Mode bằng Fn+Q",
                "Switch to Custom Mode with Fn+Q",
                "用 Fn+Q 切换到自定义模式",
                "Fn+Q로 사용자 지정 모드 전환",
                "Fn+Q でカスタムモードに切り替え",
                "สลับไปโหมดกำหนดเองด้วย Fn+Q",
            ]),
            lang.pick([
                "Cho phép bấm tổ hợp Fn+Q để chuyển nhanh sang chế độ Custom.",
                "Allow quick switching to Custom Mode with Fn+Q.",
                "允许使用 Fn+Q 快速切换到自定义模式。",
                "Fn+Q를 눌러 사용자 지정 모드로 빠르게 전환할 수 있습니다.",
                "Fn+Q でカスタムモードにすばやく切り替えられるようにします。",
                "ให้กด Fn+Q เพื่อสลับไปโหมดกำหนดเองได้",
            ]),
            power::god_mode_fnq_get(w).unwrap_or(false),
        ));
    }
    let sync_mode = settings::power_sync_mode();
    power_settings.push(combo(
        "powersync",
        "\u{E945}",
        lang.pick([
            "Đồng bộ chế độ nguồn Windows",
            "Power Mode Synchronization",
            "电源模式同步",
            "전원 모드 동기화",
            "電源モードの同期",
            "ซิงค์โหมดพลังงาน",
        ]),
        lang.pick([
            "Tự động đổi Windows Power Mode (Tiết kiệm / Cân bằng / Hiệu suất cao) khi chuyển chế độ nguồn.",
            "Automatically change Windows Power Plan or Windows Power Mode when changing Power Modes.",
            "切换电源模式时，自动更改 Windows 电源计划或 Windows 电源模式。",
            "전원 모드를 바꾸면 Windows 전원 관리 옵션 또는 Windows 전원 모드도 자동으로 바꿉니다.",
            "電源モードを変えると、Windows の電源プランまたは電源モードも自動的に変更します。",
            "เปลี่ยนแผนพลังงานหรือโหมดพลังงานของ Windows ตามโดยอัตโนมัติเมื่อสลับโหมด",
        ]),
        powersync_options(lang),
        powersync_label_tr(sync_mode, lang).to_string(),
    ));
    power_settings.push(toggle(
        "reset-battery-timer",
        "\u{E83E}",
        lang.pick([
            "Đặt lại bộ đếm \"Dùng pin từ\" khi khởi động",
            "Reset \"On battery since\" at startup",
            "启动时重置“电池使用时间”",
            "시작할 때 \"배터리 사용 시간\" 초기화",
            "起動時に「バッテリー使用時間」をリセット",
            "รีเซ็ต \"ใช้แบตเตอรี่ตั้งแต่\" เมื่อเริ่มระบบ",
        ]),
        lang.pick([
            "Đặt lại thời gian dùng pin trong mục Pin mỗi khi khởi động lại máy.",
            "Resets the counter for \"On battery since\" in the battery section when the system reboots.",
            "每次重启电脑后，重置电池页面中的“电池使用时间”计数。",
            "시스템을 다시 시작하면 배터리 항목의 \"배터리 사용 시간\"을 초기화합니다.",
            "再起動のたびに、バッテリー欄の「バッテリー使用時間」をリセットします。",
            "รีเซ็ตเวลา \"ใช้แบตเตอรี่ตั้งแต่\" ในส่วนแบตเตอรี่ทุกครั้งที่รีสตาร์ตเครื่อง",
        ]),
        settings::flag(settings::RESET_BATTERY_ON_REBOOT, false),
    ));

    let mut software = Vec::new();
    let restart_hint = lang.pick([
        "Nên khởi động lại máy sau khi thay đổi tùy chọn này.",
        "Restart is recommended after changing this option.",
        "更改此选项后建议重启电脑。",
        "이 옵션을 바꾼 뒤에는 다시 시작하는 것이 좋습니다.",
        "この設定を変更した後は再起動をおすすめします。",
        "แนะนำให้รีสตาร์ตเครื่องหลังเปลี่ยนตัวเลือกนี้",
    ]);
    let entries = [
        (
            vantage,
            "disable-vantage",
            lang.pick([
                "Vô hiệu hóa Lenovo Vantage và ImController",
                "Disable Lenovo Vantage and ImController",
                "禁用 Lenovo Vantage 和 ImController",
                "Lenovo Vantage 및 ImController 사용 안 함",
                "Lenovo Vantage と ImController を無効にする",
                "ปิดใช้งาน Lenovo Vantage และ ImController",
            ]),
            lang.pick([
                "Tắt dịch vụ Lenovo Vantage và ImController chạy nền mà không cần gỡ cài đặt.",
                "Disable Lenovo Vantage and ImController without uninstalling them.",
                "禁用 Lenovo Vantage 和 ImController，无需卸载。",
                "Lenovo Vantage와 ImController를 제거하지 않고 끕니다.",
                "Lenovo Vantage と ImController をアンインストールせずに無効にします。",
                "ปิดใช้งาน Lenovo Vantage และ ImController โดยไม่ต้องถอนการติดตั้ง",
            ]),
        ),
        (
            legion_zone,
            "disable-legionzone",
            lang.pick([
                "Vô hiệu hóa Legion Zone",
                "Disable Legion Zone",
                "禁用 Legion Zone",
                "Legion Zone 사용 안 함",
                "Legion Zone を無効にする",
                "ปิดใช้งาน Legion Zone",
            ]),
            lang.pick([
                "Tắt Lenovo Legion Zone và dịch vụ chạy nền mà không cần gỡ cài đặt.",
                "Disable Lenovo Legion Zone and its background services without uninstalling it.",
                "禁用 Lenovo Legion Zone 及其后台服务，无需卸载。",
                "Lenovo Legion Zone과 백그라운드 서비스를 제거하지 않고 끕니다.",
                "Lenovo Legion Zone とそのバックグラウンドサービスを、アンインストールせずに無効にします。",
                "ปิดใช้งาน Lenovo Legion Zone และบริการเบื้องหลังโดยไม่ต้องถอนการติดตั้ง",
            ]),
        ),
        (
            legion_space,
            "disable-legionspace",
            lang.pick([
                "Vô hiệu hóa Legion Space",
                "Disable Legion Space",
                "禁用 Legion Space",
                "Legion Space 사용 안 함",
                "Legion Space を無効にする",
                "ปิดใช้งาน Legion Space",
            ]),
            lang.pick([
                "Tắt Lenovo Legion Space và dịch vụ chạy nền mà không cần gỡ cài đặt.",
                "Disable Lenovo Legion Space and its background services without uninstalling it.",
                "禁用 Lenovo Legion Space 及其后台服务，无需卸载。",
                "Lenovo Legion Space와 백그라운드 서비스를 제거하지 않고 끕니다.",
                "Lenovo Legion Space とそのバックグラウンドサービスを、アンインストールせずに無効にします。",
                "ปิดใช้งาน Lenovo Legion Space และบริการเบื้องหลังโดยไม่ต้องถอนการติดตั้ง",
            ]),
        ),
        (
            hotkeys,
            "disable-fnkeys",
            lang.pick([
                "Vô hiệu hóa Lenovo Hotkeys",
                "Disable Lenovo Hotkeys",
                "禁用 Lenovo Hotkeys",
                "Lenovo Hotkeys 사용 안 함",
                "Lenovo Hotkeys を無効にする",
                "ปิดใช้งาน Lenovo Hotkeys",
            ]),
            lang.pick([
                "Tắt dịch vụ Lenovo Hotkeys mà không cần gỡ cài đặt, ứng dụng này sẽ xử lý phím tắt Fn thay thế.",
                "Disable Lenovo Hotkeys and its service without uninstalling it, this app will handle the Fn shortcuts instead.",
                "禁用 Lenovo Hotkeys 及其服务，无需卸载，Fn 快捷键改由本应用处理。",
                "Lenovo Hotkeys와 서비스를 제거하지 않고 끕니다. Fn 단축키는 이 앱이 대신 처리합니다.",
                "Lenovo Hotkeys とそのサービスをアンインストールせずに無効にします。Fn ショートカットはこのアプリが代わりに処理します。",
                "ปิดใช้งาน Lenovo Hotkeys และบริการโดยไม่ต้องถอนการติดตั้ง แอปนี้จะจัดการปุ่มลัด Fn แทน",
            ]),
        ),
    ];
    for (st, id, title, msg) in entries {
        if let Some(s) = st.filter(|s| *s != Status::NotFound) {
            let mut t = toggle(id, "\u{E711}", title, msg, s == Status::Disabled);
            t.hint = restart_hint;
            software.push(t);
        }
    }

    // Smart Keys: loại trừ mức tần số quét khi bấm Fn+R (tích chọn 60 Hz để giữ cố định 144 Hz)
    let mut smartkeys = Vec::new();
    let excluded = settings::excluded_refresh_rates();
    if let Ok((_, rates)) = display::refresh_rates() {
        for hz in rates {
            let title = lang.pick([
                "Loại trừ {hz} Hz khi bấm Fn+R",
                "Exclude {hz} Hz from Fn+R",
                "按 Fn+R 时跳过 {hz} Hz",
                "Fn+R에서 {hz} Hz 제외",
                "Fn+R から {hz} Hz を除外",
                "ข้าม {hz} Hz เมื่อกด Fn+R",
            ])
            .replace("{hz}", &hz.to_string());
            let msg = lang.pick([
                "Khi bật, bấm tổ hợp Fn+R sẽ bỏ qua mức {hz} Hz (bật mục 60 Hz nếu muốn giữ cố định 144 Hz).",
                "When enabled, pressing Fn+R skips {hz} Hz (tick 60 Hz to keep the screen locked at your high refresh rate).",
                "启用后，按 Fn+R 时会跳过 {hz} Hz（勾选 60 Hz 可让屏幕固定在高刷新率）。",
                "켜면 Fn+R을 누를 때 {hz} Hz를 건너뜁니다(높은 주사율로 고정하려면 60 Hz를 켜세요).",
                "オンにすると、Fn+R を押したときに {hz} Hz を飛ばします (高いリフレッシュレートに固定するには 60 Hz をオンにします)。",
                "เมื่อเปิด การกด Fn+R จะข้าม {hz} Hz (เปิดรายการ 60 Hz หากต้องการล็อกจอไว้ที่อัตรารีเฟรชสูง)",
            ])
            .replace("{hz}", &hz.to_string());
            let mut item = toggle(format!("exclude-hz-{hz}"), "\u{E7F4}", title, msg, excluded.contains(&hz));
            item.hint = lang.pick([
                "Phím tắt Fn+F9 cũng được hỗ trợ để mở nhanh cửa sổ ứng dụng từ khay hệ thống.",
                "Fn+F9 also opens Lenovo Toolkit from the system tray.",
                "也可以按 Fn+F9 从系统托盘打开 Lenovo Toolkit。",
                "Fn+F9를 눌러도 시스템 트레이에서 Lenovo Toolkit을 열 수 있습니다.",
                "Fn+F9 でもシステムトレイから Lenovo Toolkit を開けます。",
                "กด Fn+F9 เพื่อเปิด Lenovo Toolkit จากถาดระบบได้เช่นกัน",
            ]);
            smartkeys.push(item);
        }
    }
    [app, power_settings, smartkeys, software, notify_items, build_about(lang)]
}

/// Dựng 4 nhóm điều khiển (Power, Graphics, Display, Other) theo luồng dọc từ trên xuống.
/// `current_mode` do nơi gọi đọc sẵn để không hỏi WMI chế độ nguồn thêm lần nữa.
/// Hỗ trợ an toàn mọi dòng Lenovo qua driver chính hãng:
/// - Gaming (Legion / LOQ / IdeaPad Gaming): WMI GameZone + EnergyDrv.
/// - NonGaming (ThinkBook / IdeaPad / Yoga / XiaoXin / Slim / Motobook / Lenovo V): ITS (DYTC) qua EnergyDrv hoặc Windows Power Mode.
/// - ThinkPad: Windows Power Mode (đồng bộ IBMPmDrv/LITSSVC) + ngưỡng sạc pin IBMPmDrv.
#[allow(clippy::too_many_arguments)]
fn build_groups(
    lang: Lang,
    wmi: Option<&Wmi>,
    dev: Option<&Device>,
    info: Option<&MachineInfo>,
    sup: &Support,
    dgpu_awake: bool,
    current_mode: Option<PowerMode>,
    its_geek_active: bool,
    ac_connected: bool,
    // Khung hình đầu: chưa có kết nối phần cứng nhưng vẫn dựng đủ thẻ tĩnh, giá trị là "-" hoặc "đang đọc".
    loading: bool,
) -> [Vec<ItemSnap>; 4] {
    let class = info.map_or(DeviceClass::Gaming, MachineInfo::class);
    let mut power_items = Vec::new();
    let mut graphics = Vec::new();
    let mut display = Vec::new();
    let mut other = Vec::new();

    // 1. Power — chọn đúng cơ chế chính hãng theo từng dòng máy
    match class {
        DeviceClass::Gaming => {
            let modes: Vec<PowerMode> = info
                .map(|i| i.supported_power_modes.clone())
                .filter(|m| !m.is_empty())
                .unwrap_or_else(|| vec![PowerMode::Quiet, PowerMode::Balance, PowerMode::Performance]);
            let mut pm = combo(
                "powermode",
                "\u{E945}",
                lang.pick(["Chế độ nguồn", "Power Mode", "电源模式", "전원 모드", "電源モード", "โหมดพลังงาน"]),
                lang.pick([
                    "Chuyển chế độ hiệu năng. Có thể bấm tổ hợp phím Fn+Q để đổi nhanh.",
                    "Change performance mode. Performance mode can also be changed with Fn+Q.",
                    "切换性能模式，也可以按 Fn+Q 切换。",
                    "성능 모드를 바꿉니다. Fn+Q로도 바꿀 수 있습니다.",
                    "パフォーマンスモードを切り替えます。Fn+Q でも切り替えられます。",
                    "เปลี่ยนโหมดประสิทธิภาพ กด Fn+Q เพื่อเปลี่ยนได้เช่นกัน",
                ]),
                modes.iter().map(|m| power_label_tr(*m, lang).to_string()).collect(),
                current_mode.map_or_else(|| DASH.to_string(), |m| power_label_tr(m, lang).to_string()),
            );
            let ai_gear = current_mode == Some(PowerMode::Balance) && info.is_some_and(|i| i.properties.supports_ai_mode);
            let custom_gear = current_mode == Some(PowerMode::GodMode)
                && info.is_some_and(|i| i.properties.god_mode_platform == Some(GodModePlatform::Legion));
            if ai_gear || custom_gear {
                pm.kind = 2;
                pm.on = custom_gear;
            }
            power_items.push(pm);
        }
        DeviceClass::NonGaming => {
            if sup.its
                && let Some(d) = dev
            {
                let modes = its::supported_modes(d);
                let cur = its::get(d, its_geek_active, ac_connected).ok().flatten();
                power_items.push(combo(
                    "itsmode",
                    "\u{E945}",
                    lang.pick([
                        "Chế độ nhiệt & quạt (ITS)",
                        "Thermal Mode (ITS)",
                        "散热模式 (ITS)",
                        "냉각 모드(ITS)",
                        "冷却モード (ITS)",
                        "โหมดระบายความร้อน (ITS)",
                    ]),
                    lang.pick([
                        "Chuyển chế độ tản nhiệt và quạt chính hãng Lenovo Intelligent Cooling qua EnergyDrv.",
                        "Change official Lenovo Intelligent Cooling thermal & fan profile via EnergyDrv.",
                        "通过 EnergyDrv 切换 Lenovo 官方智能散热和风扇方案。",
                        "EnergyDrv를 통해 Lenovo 공식 지능형 냉각 및 팬 프로필을 바꿉니다.",
                        "EnergyDrv 経由で Lenovo 公式のインテリジェント冷却とファンのプロファイルを切り替えます。",
                        "เปลี่ยนโปรไฟล์ระบายความร้อนและพัดลม Intelligent Cooling ของ Lenovo ผ่าน EnergyDrv",
                    ]),
                    modes.iter().map(|m| its_label_tr(*m, lang).to_string()).collect(),
                    cur.map_or_else(|| DASH.to_string(), |m| its_label_tr(m, lang).to_string()),
                ));
            } else {
                let cur = power::get_windows_power_mode().ok();
                power_items.push(combo(
                    "winpowermode",
                    "\u{E945}",
                    lang.pick(["Chế độ nguồn", "Power Mode", "电源模式", "전원 모드", "電源モード", "โหมดพลังงาน"]),
                    lang.pick([
                        "Chuyển chế độ nguồn Windows (tự động đồng bộ vào dịch vụ tản nhiệt chính hãng Lenovo).",
                        "Change Windows Power Mode (synced automatically with Lenovo Intelligent Thermal Solution).",
                        "切换 Windows 电源模式（自动与 Lenovo 智能散热方案同步）。",
                        "Windows 전원 모드를 바꿉니다(Lenovo 지능형 냉각 솔루션과 자동 동기화).",
                        "Windows の電源モードを切り替えます (Lenovo の冷却サービスと自動的に同期)。",
                        "เปลี่ยนโหมดพลังงานของ Windows (ซิงค์กับระบบระบายความร้อนของ Lenovo โดยอัตโนมัติ)",
                    ]),
                    win_power_options(lang),
                    cur.map_or_else(|| DASH.to_string(), |m| win_power_label_tr(m, lang).to_string()),
                ));
            }
        }
        DeviceClass::ThinkPad => {
            let cur = power::get_windows_power_mode().ok();
            power_items.push(combo(
                "winpowermode",
                "\u{E945}",
                lang.pick([
                    "Chế độ nguồn (ThinkPad)",
                    "Power Mode (ThinkPad)",
                    "电源模式 (ThinkPad)",
                    "전원 모드(ThinkPad)",
                    "電源モード (ThinkPad)",
                    "โหมดพลังงาน (ThinkPad)",
                ]),
                lang.pick([
                    "Chuyển chế độ nguồn Windows đồng bộ trực tiếp vào driver chính hãng IBMPmDrv / tản nhiệt ThinkPad.",
                    "Change Windows Power Mode synced directly with Lenovo IBMPmDrv / Intelligent Thermal Solution.",
                    "切换 Windows 电源模式，直接与 Lenovo IBMPmDrv / 智能散热方案同步。",
                    "Windows 전원 모드를 바꾸고 Lenovo IBMPmDrv / 지능형 냉각 솔루션과 바로 동기화합니다.",
                    "Windows の電源モードを切り替え、Lenovo IBMPmDrv / 冷却サービスと直接同期します。",
                    "เปลี่ยนโหมดพลังงานของ Windows โดยซิงค์กับ Lenovo IBMPmDrv / ระบบระบายความร้อนโดยตรง",
                ]),
                win_power_options(lang),
                cur.map_or_else(|| DASH.to_string(), |m| win_power_label_tr(m, lang).to_string()),
            ));
        }
    }

    if (sup.battery_mode && dev.is_some()) || (loading && class == DeviceClass::Gaming) {
        power_items.push(combo(
            "batterymode",
            "\u{E83E}",
            lang.pick(["Chế độ pin", "Battery Mode", "电池模式", "배터리 모드", "バッテリーモード", "โหมดแบตเตอรี่"]),
            lang.pick([
                "Chọn chế độ sạc và bảo vệ tuổi thọ pin.",
                "Choose how the battery is charged.",
                "选择电池的充电方式。",
                "배터리 충전 방식을 선택합니다.",
                "バッテリーの充電方法を選択します。",
                "เลือกวิธีชาร์จแบตเตอรี่",
            ]),
            battery_options(lang),
            dev.and_then(|d| battery::get(d).ok()).map_or_else(|| DASH.to_string(), |b| battery_label_tr(b, lang).to_string()),
        ));
    }
    if sup.charge_threshold {
        let th = threshold::get().ok();
        let enabled = th.is_some_and(|t| t.enabled);
        let desc = match th {
            Some(t) => lang.pick([
                "Giới hạn ngưỡng sạc pin qua driver chính hãng IBMPmDrv (bắt đầu {start}%, dừng {stop}%).",
                "Limit battery charging via official IBMPmDrv (start at {start}%, stop at {stop}%).",
                "通过官方 IBMPmDrv 限制电池充电（{start}% 开始，{stop}% 停止）。",
                "공식 IBMPmDrv로 배터리 충전을 제한합니다({start}%에서 시작, {stop}%에서 중지).",
                "公式の IBMPmDrv でバッテリーの充電を制限します ({start}% で開始、{stop}% で停止)。",
                "จำกัดการชาร์จแบตเตอรี่ผ่าน IBMPmDrv ของ Lenovo (เริ่มที่ {start}% หยุดที่ {stop}%)",
            ])
            .replace("{start}", &t.start.to_string())
            .replace("{stop}", &t.stop.to_string()),
            None => lang.pick([
                "Giới hạn ngưỡng sạc pin qua driver chính hãng IBMPmDrv (75%–80%).",
                "Limit battery charging via official IBMPmDrv (75%–80%).",
                "通过官方 IBMPmDrv 限制电池充电 (75%–80%)。",
                "공식 IBMPmDrv로 배터리 충전을 제한합니다(75%–80%).",
                "公式の IBMPmDrv でバッテリーの充電を制限します (75%–80%)。",
                "จำกัดการชาร์จแบตเตอรี่ผ่าน IBMPmDrv ของ Lenovo (75%–80%)",
            ])
            .to_string(),
        };
        power_items.push(toggle(
            "chargethreshold",
            "\u{E83E}",
            lang.pick([
                "Ngưỡng bảo vệ sạc pin",
                "Battery Charge Threshold",
                "电池充电阈值",
                "배터리 충전 한도",
                "バッテリー充電しきい値",
                "เกณฑ์การชาร์จแบตเตอรี่",
            ]),
            desc,
            enabled,
        ));
    }
    if sup.night && (dev.is_some() || loading) {
        power_items.push(toggle(
            "nightcharge",
            "\u{E708}",
            lang.pick(["Sạc pin qua đêm", "Overnight Battery Charging", "夜间充电", "야간 충전", "夜間充電", "ชาร์จข้ามคืน"]),
            lang.pick([
                "Khi bật, máy giữ mức sạc 80% ban đêm và tự sạc đầy 100% trước khi bạn dùng vào buổi sáng.",
                "When enabled, this device will charge to 80% when plugged in overnight and finish charging to 100% by the time you use this device in the morning.",
                "启用后，夜间接通电源时先充到 80%，并在早晨使用前充到 100%。",
                "켜면 밤새 전원에 연결해 둘 때 80%까지 충전하고, 아침에 사용하기 전에 100%까지 충전합니다.",
                "オンにすると、夜間の接続中は 80% まで充電し、朝使う前に 100% まで充電します。",
                "เมื่อเปิด เครื่องจะชาร์จถึง 80% ในตอนกลางคืน แล้วชาร์จต่อจนเต็ม 100% ก่อนคุณใช้งานตอนเช้า",
            ]),
            dev.and_then(|d| energy::night_charge_get(d).ok()).unwrap_or(false),
        ));
    }
    if sup.usb && (dev.is_some() || loading) {
        power_items.push(combo(
            "usb",
            "\u{E88E}",
            lang.pick(["Luôn bật sạc USB", "Always on USB", "USB 持续供电", "USB 상시 충전", "USB 常時給電", "จ่ายไฟ USB ตลอดเวลา"]),
            lang.pick([
                "Cấp nguồn sạc cho thiết bị USB ngay cả khi tắt máy, ngủ hoặc ngủ đông.",
                "Charge USB devices, when the laptop is off, sleeping or hibernated.",
                "笔记本关机、睡眠或休眠时仍可为 USB 设备充电。",
                "노트북이 꺼져 있거나 절전 또는 최대 절전 상태일 때도 USB 장치를 충전합니다.",
                "電源オフ、スリープ、休止状態でも USB デバイスを充電します。",
                "ชาร์จอุปกรณ์ USB ได้แม้ปิดเครื่อง สลีป หรือไฮเบอร์เนต",
            ]),
            usb_options(lang),
            dev.and_then(|d| energy::usb_get(d).ok()).map_or_else(|| DASH.to_string(), |u| usb_label_tr(u, lang).to_string()),
        ));
    }

    // 2. Graphics (GPU Working Mode, Discrete GPU, Overclock GPU — chỉ cho nhóm Gaming có WMI GameZone)
    if class == DeviceClass::Gaming && ((wmi.is_some() && info.is_some()) || loading) {
        // Chưa biết máy hỗ trợ gì (khung hình đầu): cứ hiện đủ lựa chọn, sau khi dò xong sẽ thu lại cho đúng.
        let gsync_sup = info.is_none_or(|i| i.properties.supports_gsync);
        let igpu_sup = info.is_none_or(|i| i.properties.supports_igpu_mode);
        let hmodes = gamezone::hybrid_supported_modes(gsync_sup, igpu_sup);
        if !hmodes.is_empty() {
            let cur_hybrid = wmi.and_then(|w| gamezone::hybrid_get(w, gsync_sup, igpu_sup).ok());
            let mut gm = combo(
                "hybridmode",
                "\u{E7F4}",
                lang.pick([
                    "Chế độ hoạt động GPU",
                    "GPU Working Mode",
                    "显卡工作模式",
                    "GPU 작동 모드",
                    "GPU 動作モード",
                    "โหมดการทำงานของ GPU",
                ]),
                lang.pick([
                    "Chọn chế độ vận hành giữa card tích hợp (iGPU) và card rời (dGPU).",
                    "Select GPU operating mode based on your computer's usage and power conditions.",
                    "根据使用情况和供电状态选择显卡工作模式。",
                    "사용 환경과 전원 상태에 맞는 GPU 작동 모드를 선택합니다.",
                    "用途と電源の状態に合わせて GPU の動作モードを選択します。",
                    "เลือกโหมดการทำงานของ GPU ตามการใช้งานและแหล่งจ่ายไฟ",
                ]),
                hmodes.iter().map(|m| hybrid_label_tr(*m, lang).to_string()).collect(),
                cur_hybrid.map_or_else(|| DASH.to_string(), |m| hybrid_label_tr(m, lang).to_string()),
            );
            gm.hint = lang.pick([
                "Chuyển chế độ Hybrid / dGPU có thể cần khởi động lại máy.",
                "Switching modes may require restart.",
                "切换模式可能需要重启电脑。",
                "모드를 바꾸면 다시 시작해야 할 수 있습니다.",
                "モードの切り替えには再起動が必要な場合があります。",
                "การสลับโหมดอาจต้องรีสตาร์ตเครื่อง",
            ]);
            graphics.push(gm);
        }
        // Như DiscreteGPUControl của bản gốc: dòng trạng thái và nút "Ngắt kích hoạt", nút chỉ bấm được khi card đang chạy.
        let dgpu_state = if loading {
            lang.pick(["Đang đọc thông tin...", "Reading...", "正在读取...", "읽는 중...", "読み込み中...", "กำลังอ่านข้อมูล..."])
        } else if dgpu_awake {
            lang.pick([
                "Trạng thái: Đang hoạt động",
                "Status: Active",
                "状态：运行中",
                "상태: 작동 중",
                "状態: 動作中",
                "สถานะ: กำลังทำงาน",
            ])
        } else {
            lang.pick([
                "Trạng thái: Đã tắt nguồn",
                "Status: Powered off",
                "状态：已断电",
                "상태: 전원 꺼짐",
                "状態: 電源オフ",
                "สถานะ: ปิดไฟแล้ว",
            ])
        };
        let mut dgpu = button(
            "dgpu",
            "\u{E950}",
            lang.pick([
                "Card đồ họa rời (dGPU)",
                "Discrete GPU",
                "独立显卡 (dGPU)",
                "외장 GPU(dGPU)",
                "専用 GPU (dGPU)",
                "การ์ดจอแยก (dGPU)",
            ]),
            lang.pick([
                "Ngắt card đồ họa rời khi nó đang chạy mà không cần dùng.",
                "Disable discrete GPU, if it is active unnecessarily.",
                "独立显卡无需运行却处于活动状态时，将其停用。",
                "외장 GPU가 불필요하게 작동 중이면 끕니다.",
                "不要なのに専用 GPU が動作しているときに停止します。",
                "หยุดการ์ดจอแยกเมื่อทำงานอยู่โดยไม่จำเป็น",
            ]),
            lang.pick(["Ngắt kích hoạt", "Deactivate", "停用", "비활성화", "停止", "หยุดทำงาน"]),
            dgpu_awake && !loading,
        );
        dgpu.hint = dgpu_state;
        graphics.push(dgpu);
        if sup.gpu_oc {
            graphics.push(toggle(
                "gpu-oc",
                "\u{E945}",
                lang.pick(["Ép xung GPU", "Overclock GPU", "显卡超频", "GPU 오버클럭", "GPU オーバークロック", "โอเวอร์คล็อก GPU"]),
                lang.pick([
                    "Tăng hiệu năng xử lý đồ họa bằng cách ép xung card rời.",
                    "Increase performance by overclocking discrete GPU.",
                    "对独立显卡超频以提升性能。",
                    "외장 GPU를 오버클럭해 성능을 높입니다.",
                    "専用 GPU をオーバークロックして性能を上げます。",
                    "เพิ่มประสิทธิภาพด้วยการโอเวอร์คล็อกการ์ดจอแยก",
                ]),
                settings::flag(settings::GPU_OVERCLOCK_ENABLED, false),
            ));
        }
    }

    // 3. Display (Refresh Rate + Over Drive)
    if let Ok((cur_hz, rates)) = display::refresh_rates()
        && !rates.is_empty()
    {
        display.push(combo(
            "refreshrate",
            "\u{E7F4}",
            lang.pick(["Tần số quét màn hình", "Refresh Rate", "刷新率", "화면 주사율", "リフレッシュレート", "อัตรารีเฟรช"]),
            lang.pick([
                "Đổi tần số quét của màn hình tích hợp. Có thể bấm tổ hợp phím Fn+R để chuyển nhanh.",
                "Change refresh rate of the built-in display. You can also use Fn+R shortcut.",
                "更改内置屏幕的刷新率，也可以按 Fn+R 切换。",
                "내장 화면의 주사율을 바꿉니다. Fn+R로도 바꿀 수 있습니다.",
                "内蔵ディスプレイのリフレッシュレートを変更します。Fn+R でも切り替えられます。",
                "เปลี่ยนอัตรารีเฟรชของจอในตัว กด Fn+R เพื่อเปลี่ยนได้เช่นกัน",
            ]),
            rates.iter().map(|hz| format!("{hz} Hz")).collect(),
            format!("{cur_hz} Hz"),
        ));
    }
    if sup.overdrive {
        display.push(toggle(
            "overdrive",
            "\u{E706}",
            lang.pick([
                "Tăng tốc màn hình (Over Drive)",
                "Over Drive",
                "屏幕加速 (Over Drive)",
                "오버드라이브",
                "オーバードライブ",
                "Over Drive",
            ]),
            lang.pick([
                "Giảm thời gian phản hồi điểm ảnh của màn hình tích hợp.",
                "Improve response time of the built-in display.",
                "缩短内置屏幕的响应时间。",
                "내장 화면의 응답 속도를 높입니다.",
                "内蔵ディスプレイの応答速度を上げます。",
                "ลดเวลาตอบสนองของจอในตัว",
            ]),
            wmi.and_then(|w| gamezone::get_with(w, Feature::OverDrive).ok()).is_some_and(|v| v == 1),
        ));
    }

    // 4. Other
    if sup.kbd_max >= 1 && (dev.is_some() || loading) {
        other.push(combo(
            "kbd",
            "\u{E765}",
            lang.pick(["Đèn nền bàn phím", "Keyboard backlight", "键盘背光", "키보드 백라이트", "キーボードバックライト", "ไฟคีย์บอร์ด"]),
            lang.pick([
                "Có thể đổi nhanh độ sáng đèn phím bằng tổ hợp Fn+Space.",
                "You can change brightness with Fn+Space.",
                "也可以按 Fn+空格键调节亮度。",
                "Fn+Space로 밝기를 바꿀 수 있습니다.",
                "Fn+Space で明るさを変更できます。",
                "กด Fn+Space เพื่อเปลี่ยนความสว่างได้",
            ]),
            kbd_options_tr(sup.kbd_max, lang),
            dev.and_then(|d| energy::kbd_get(d).ok()).map_or_else(|| DASH.to_string(), |l| kbd_label_tr(l, lang).to_string()),
        ));
    }
    if sup.logo || sup.ports {
        let on = |light| wmi.and_then(|w| lighting::get(w, light).ok()).is_some_and(|v| v == 1);
        if sup.logo {
            other.push(toggle(
                "logo",
                "\u{E706}",
                lang.pick([
                    "Đèn logo nắp máy",
                    "Panel logo backlight",
                    "A 面 Logo 灯",
                    "덮개 로고 조명",
                    "天板ロゴライト",
                    "ไฟโลโก้ฝาหลัง",
                ]),
                lang.pick([
                    "Bật hoặc tắt đèn biểu tượng trên mặt lưng màn hình.",
                    "Turn on or off the backlight on the lid of the laptop.",
                    "打开或关闭笔记本顶盖上的灯。",
                    "노트북 덮개의 조명을 켜거나 끕니다.",
                    "ノート PC の天板のライトをオン・オフします。",
                    "เปิดหรือปิดไฟบนฝาหลังของเครื่อง",
                ]),
                on(Light::Logo),
            ));
        }
        if sup.ports {
            other.push(toggle(
                "ports",
                "\u{E88E}",
                lang.pick(["Đèn cổng kết nối sau máy", "Ports backlight", "接口背光", "포트 조명", "ポートライト", "ไฟพอร์ต"]),
                lang.pick([
                    "Bật hoặc tắt đèn chiếu sáng các cổng kết nối phía sau máy.",
                    "Turn on or off backlight of the ports on the back of the laptop.",
                    "打开或关闭笔记本后部接口的灯。",
                    "노트북 뒷면 포트의 조명을 켜거나 끕니다.",
                    "ノート PC 背面のポートのライトをオン・オフします。",
                    "เปิดหรือปิดไฟที่พอร์ตด้านหลังเครื่อง",
                ]),
                on(Light::Ports),
            ));
        }
    }
    if sup.touchpad {
        other.push(toggle(
            "touchpad",
            "\u{E772}",
            lang.pick(["Khóa Touchpad", "Touchpad Lock", "触摸板锁定", "터치패드 잠금", "タッチパッドロック", "ล็อกทัชแพด"]),
            lang.pick([
                "Vô hiệu hóa bàn di chuột cảm ứng.",
                "Disable touchpad.",
                "禁用触摸板。",
                "터치패드를 사용하지 않습니다.",
                "タッチパッドを無効にします。",
                "ปิดใช้งานทัชแพด",
            ]),
            wmi.and_then(|w| gamezone::get_with(w, Feature::TouchpadLock).ok()).is_some_and(|v| v == 1),
        ));
    }
    if sup.fnlock && ((dev.is_some() && info.is_some()) || loading) {
        other.push(toggle(
            "fnlock",
            "\u{E765}",
            lang.pick(["Khóa phím Fn", "Fn Lock", "Fn 锁定", "Fn 잠금", "Fn ロック", "ล็อกปุ่ม Fn"]),
            lang.pick([
                "Sử dụng chức năng phụ của dãy phím F1-F12 mà không cần giữ phím Fn.",
                "Use secondary functions of F1-F12 keys without holding Fn key.",
                "无需按住 Fn 键即可使用 F1-F12 的第二功能。",
                "Fn 키를 누르지 않고 F1-F12의 보조 기능을 사용합니다.",
                "Fn キーを押さずに F1～F12 の第 2 機能を使用します。",
                "ใช้ฟังก์ชันรองของปุ่ม F1-F12 โดยไม่ต้องกด Fn ค้าง",
            ]),
            dev.zip(info)
                .and_then(|(d, i)| energy::fn_lock_get(d).ok().map(|hw| energy::fn_lock_translate(i.series, hw)))
                .unwrap_or(false),
        ));
    }
    if sup.winkey {
        other.push(toggle(
            "winkey",
            "\u{E765}",
            lang.pick([
                "Khóa phím Windows",
                "Windows Key Lock",
                "Windows 键锁定",
                "Windows 키 잠금",
                "Windows キーロック",
                "ล็อกปุ่ม Windows",
            ]),
            lang.pick([
                "Khóa phím Windows để tránh bấm nhầm khi chơi game (chỉ áp dụng cho bàn phím máy).",
                "Only works on built-in keyboard.",
                "仅对内置键盘有效。",
                "내장 키보드에만 적용됩니다.",
                "内蔵キーボードでのみ有効です。",
                "ใช้ได้กับคีย์บอร์ดในตัวเท่านั้น",
            ]),
            wmi.and_then(|w| gamezone::get_with(w, Feature::WinKey).ok()).is_some_and(|v| v == 1),
        ));
    }

    [power_items, graphics, display, other]
}

fn row(label: &'static str, value: impl Into<String>, fraction: f32) -> RowSnap {
    RowSnap { label, value: value.into(), fraction }
}

/// Số liệu NVAPI chỉ khi card rời đang thức; card ngủ hoặc không có card NVIDIA thì trả về rỗng.
fn gpu_stats_if_awake(awake: Option<bool>) -> sysstat::GpuStats {
    if awake == Some(true) { sysstat::gpu_stats() } else { sysstat::GpuStats::default() }
}

/// Các hàng của trang Pin: (tiêu đề, mô tả, giá trị).
type BatteryRows = Vec<(&'static str, &'static str, String)>;

/// Phần trăm và trạng thái pin rút gọn (khi không ở trang Pin hoặc chưa đọc được chi tiết từ driver).
/// `bat` là (phần trăm, đang cắm sạc, đang sạc); trả về (phần trăm, trạng thái, cảnh báo, hàng chi tiết).
fn plain_battery(bat: Option<(Option<u8>, bool, bool)>, lang: Lang) -> (String, String, String, Option<BatteryRows>) {
    let status = match bat {
        Some((_, true, true)) => lang.pick([
            "Đã cắm sạc, đang sạc...",
            "Connected, charging...",
            "已接通电源，正在充电...",
            "전원 연결됨, 충전 중...",
            "電源接続、充電中...",
            "เสียบปลั๊กแล้ว กำลังชาร์จ...",
        ]),
        Some((_, true, false)) => lang.pick([
            "Đã cắm sạc, không sạc",
            "Connected, not charging",
            "已接通电源，未充电",
            "전원 연결됨, 충전 안 함",
            "電源接続、充電していません",
            "เสียบปลั๊กแล้ว ไม่ได้ชาร์จ",
        ]),
        Some(_) => lang.pick(["Đang dùng pin", "Discharging", "正在使用电池", "배터리 사용 중", "バッテリー使用中", "กำลังใช้แบตเตอรี่"]),
        None => DASH,
    };
    (percent(bat.and_then(|b| b.0).map(u32::from)), status.into(), String::new(), None)
}

struct Worker {
    lang: Lang,
    wmi: Option<Wmi>,
    dev: Option<Device>,
    info: Option<MachineInfo>,
    profile: Option<&'static Profile>,
    fan_max: (i32, i32),
    cpu: CpuMeter,
    cpu_name: String,
    gpu_name: String,
    support: Option<Support>,
    support_without_info: bool,
    autorun: Option<AutorunState>,
    custom: Option<Editor>,
    custom_note: String,
    custom_applied: bool,
    hw_overview: Option<sysstat::HardwareOverview>,
    /// Kết quả đọc phần cứng chạy nền từ lúc khởi động (cũng cấp tên CPU/GPU cho bảng cảm biến).
    hw_rx: Option<mpsc::Receiver<sysstat::HardwareOverview>>,
    /// Trạng thái Autorun đọc nền từ lúc khởi động (đọc cần chạy PowerShell, mất khoảng một giây).
    autorun_rx: Option<mpsc::Receiver<AutorunState>>,
    device_info_due: bool,
    op_list_cache: Option<Vec<(String, i32)>>,
    rate_tracker: RateTracker,
    /// Mức pin / công suất 60 phút gần nhất cho biểu đồ trang Pin.
    history: BatteryHistory,
    started: Instant,
    its_geek_active: bool,
    visible: bool,
    page: i32,
    last_error: String,
    tick: u32,
    items_due: bool,
    settings_due: bool,
}

impl Worker {
    /// Áp dụng lại các cờ "chặn phần mềm Lenovo" khi khởi động (như bản C#): chỉ khi phần mềm đang chạy.
    fn enforce_software_flags() -> String {
        let wanted = [
            (Software::FnKeys, settings::DISABLE_LENOVO_HOTKEYS, true),
            (Software::Vantage, settings::DISABLE_VANTAGE, false),
            (Software::LegionZone, settings::DISABLE_LEGION_ZONE, false),
            (Software::LegionSpace, settings::DISABLE_LEGION_SPACE, false),
        ];
        let mut errors = Vec::new();
        for (sw, key, default) in wanted {
            if settings::flag(key, default) && disabler::status(sw).is_ok_and(|s| s == Status::Enabled) {
                match disabler::disable(sw) {
                    Ok(r) if r.status == Status::Enabled => errors.push(format!("{} may not have been disabled", sw.name())),
                    Ok(_) => {}
                    Err(e) => errors.push(format!("{}: {}", sw.name(), explain(e))),
                }
            }
        }
        errors.join(" · ")
    }

    fn new(
        start_visible: bool,
        hw_rx: Option<mpsc::Receiver<sysstat::HardwareOverview>>,
        autorun_rx: Option<mpsc::Receiver<AutorunState>>,
    ) -> Self {
        let mut cpu = CpuMeter::new();
        let _ = cpu.sample(); // mồi mẫu đầu tiên để lần mở cửa sổ có ngay % CPU
        let wmi = Wmi::open().ok();
        let info = wmi.as_ref().and_then(|w| compat::detect_with(w).ok());
        Self {
            lang: settings::lang(),
            wmi,
            autorun: None,
            dev: battery::open().ok(),
            info,
            profile: None,
            fan_max: (0, 0),
            cpu,
            cpu_name: String::new(),
            gpu_name: String::new(),
            support: None,
            support_without_info: false,
            custom: None,
            custom_note: String::new(),
            custom_applied: false,
            hw_overview: None,
            hw_rx,
            autorun_rx,
            device_info_due: false,
            op_list_cache: None,
            rate_tracker: RateTracker::default(),
            history: BatteryHistory::default(),
            started: Instant::now(),
            its_geek_active: false,
            visible: start_visible,
            page: 0,
            last_error: String::new(),
            tick: 0,
            items_due: true,
            settings_due: true,
        }
    }

    /// Lấy kết quả đọc phần cứng nền; `wait` thì chờ nếu chưa xong (thay vì đọc lại lần nữa).
    /// Lần đầu có kết quả cũng điền tên CPU/GPU cho bảng cảm biến.
    fn hw(&mut self, wait: bool) -> Option<&sysstat::HardwareOverview> {
        if self.hw_overview.is_none() {
            let got = self.hw_rx.as_ref().and_then(|rx| if wait { rx.recv().ok() } else { rx.try_recv().ok() });
            let hw = match got {
                Some(hw) => hw,
                None if wait => sysstat::hardware_overview(), // luồng nền không có/đã chết
                None => return None,
            };
            self.cpu_name = sysstat::short_cpu_name(&hw.cpu_full_name);
            self.gpu_name = hw
                .gpus
                .iter()
                .find(|g| !g.is_shared)
                .or(hw.gpus.first())
                .map(|g| sysstat::short_gpu_name(&g.name))
                .unwrap_or_default();
            self.hw_overview = Some(hw);
        }
        self.hw_overview.as_ref()
    }

    /// Đổi chế độ nguồn theo quy tắc của bản gốc (hỗ trợ, cắm sạc, lỗi BIOS), xem `power::switch_with`.
    fn switch_power(&mut self, mode: PowerMode) -> Result<(), String> {
        let _ = self.ensure_wmi();
        let w = self.wmi.as_ref().ok_or("WMI unavailable")?;
        power::switch_with(w, self.info.as_ref(), mode).map_err(explain)
    }

    /// Trạng thái Autorun: lấy kết quả đọc nền nếu có (chờ nếu chưa xong), không thì tự đọc.
    fn autorun_state(&mut self) -> AutorunState {
        if let Some(s) = self.autorun {
            return s;
        }
        let s = self
            .autorun_rx
            .take()
            .and_then(|rx| rx.recv().ok())
            .unwrap_or_else(|| autorun::state().unwrap_or(AutorunState::Disabled));
        self.autorun = Some(s);
        s
    }

    fn device_class(&self) -> DeviceClass {
        self.info.as_ref().map_or(DeviceClass::Gaming, MachineInfo::class)
    }

    /// Thiết bị thuộc nhóm gaming (hoặc chưa rõ).
    fn gaming(&self) -> bool {
        self.device_class() == DeviceClass::Gaming
    }

    /// Đọc nhanh số liệu cho tooltip khay (chỉ chạy khi rê chuột vào biểu tượng) rồi gửi cho cửa sổ tooltip.
    fn show_tooltip(&mut self) {
        let lang = self.lang;
        let sensors = if self.gaming() {
            let _ = self.ensure_wmi();
            if self.profile.is_none()
                && let Some(w) = self.wmi.as_ref()
            {
                self.profile = fan::detect(w).ok();
            }
            match (self.wmi.as_ref(), self.profile) {
                (Some(w), Some(p)) => fan::read(w, p).ok(),
                _ => None,
            }
        } else {
            None
        };
        // % CPU cần hai mẫu cách nhau: lấy mẫu mồi rồi đọc lại sau một khoảng ngắn.
        let _ = self.cpu.sample();
        thread::sleep(Duration::from_millis(250));
        let cpu_util = self.cpu.sample();

        let (cpu_temp, ec_gpu_temp, cpu_fan, gpu_fan) =
            sensors.map_or((-1, -1, -1, -1), |x| (x.cpu_temp, x.gpu_temp, x.cpu_fan_rpm, x.gpu_fan_rpm));
        // Chỉ hỏi NVAPI khi card rời đang thức (hỏi lúc nó ngủ sẽ đánh thức nó); nhiệt độ ưu tiên NVAPI rồi mới tới EC như bản C#.
        let nv = gpu_stats_if_awake(sysstat::nvidia_gpu_awake());
        let gpu_temp = nv.temp_c.unwrap_or(ec_gpu_temp);
        let bat = sysstat::battery().ok();
        let ac_online = bat.is_some_and(|b| b.ac_online);
        let mode = match self.device_class() {
            DeviceClass::Gaming => self
                .wmi
                .as_ref()
                .and_then(|w| power::get_with(w).ok())
                .map_or_else(|| DASH.to_string(), |m| power_label_tr(m, lang).to_string()),
            DeviceClass::NonGaming => {
                if let Some(d) = self.dev.as_ref()
                    && self.support.is_some_and(|s| s.its)
                {
                    its::get(d, self.its_geek_active, ac_online)
                        .ok()
                        .flatten()
                        .map_or_else(|| DASH.to_string(), |m| its_label_tr(m, lang).to_string())
                } else {
                    power::get_windows_power_mode()
                        .ok()
                        .map_or_else(|| DASH.to_string(), |m| win_power_label_tr(m, lang).to_string())
                }
            }
            DeviceClass::ThinkPad => power::get_windows_power_mode()
                .ok()
                .map_or_else(|| DASH.to_string(), |m| win_power_label_tr(m, lang).to_string()),
        };
        let mem = sysstat::memory().ok();

        let mut lines = vec![lenovo_toolkit::app_title(), format!("{}: {mode}", lang.pick([
            "Chế độ nguồn",
            "Power mode",
            "电源模式",
            "전원 모드",
            "電源モード",
            "โหมดพลังงาน",
        ]))];
        if self.gaming() {
            lines.push(format!("CPU:  {} · {} · {}", percent(cpu_util), temp(cpu_temp), rpm(cpu_fan)));
            lines.push(format!("GPU:  {} · {} · {}", percent(nv.utilization), temp(gpu_temp), rpm(gpu_fan)));
        } else {
            lines.push(format!("CPU:  {}", percent(cpu_util)));
            lines.push(format!("GPU:  {} · {}", percent(nv.utilization), temp(gpu_temp)));
        }
        lines.push(format!(
            "RAM:  {}",
            mem.map_or_else(|| DASH.to_string(), |m| format!("{} ({}%)", ram_text(m.used_gb, m.total_gb), m.load_percent))
        ));
        lines.push(match bat {
            Some(b) => {
                let state = if b.ac_online && b.charging {
                    lang.pick(["đang sạc", "charging", "充电中", "충전 중", "充電中", "กำลังชาร์จ"])
                } else if b.ac_online {
                    "AC"
                } else {
                    lang.pick(["dùng pin", "on battery", "使用电池", "배터리 사용", "バッテリー使用", "ใช้แบตเตอรี่"])
                };
                format!("{}:  {} · {state}", lang.pick(["Pin", "Battery", "电池", "배터리", "バッテリー", "แบตเตอรี่"]), percent(b.percent.map(u32::from)))
            }
            None => format!("{}:  {DASH}", lang.pick(["Pin", "Battery", "电池", "배터리", "バッテリー", "แบตเตอรี่"])),
        });
        tray::show_tooltip(lines);
    }

    fn ensure_wmi(&mut self) -> Option<&Wmi> {
        if self.wmi.is_none() {
            self.wmi = Wmi::open().ok();
        }
        self.wmi.as_ref()
    }

    fn apply(&mut self, cmd: Cmd) {
        self.items_due = true;
        let result = match cmd {
            Cmd::Refresh => Ok(()),
            Cmd::SetPage(p) => {
                self.page = p;
                if p == 2 {
                    self.settings_due = true;
                }
                Ok(())
            }
            Cmd::SetVisible(v) => {
                self.visible = v;
                if v {
                    let _ = self.cpu.sample();
                }
                Ok(())
            }
            Cmd::Tooltip => Ok(()),
            Cmd::QuickPower(mode) => match self.device_class() {
                DeviceClass::Gaming => self.switch_power(mode),
                DeviceClass::NonGaming if self.support.is_some_and(|s| s.its) => {
                    let target = match mode {
                        PowerMode::Quiet => ItsMode::Cool,
                        PowerMode::Balance => ItsMode::Auto,
                        PowerMode::Performance | PowerMode::Extreme | PowerMode::GodMode => ItsMode::Performance,
                    };
                    let ac = sysstat::battery().is_ok_and(|b| b.ac_online);
                    self.its_geek_active = false;
                    self.dev().and_then(|d| its::set(d, target, ac).map_err(explain))
                }
                DeviceClass::NonGaming | DeviceClass::ThinkPad => {
                    let target = match mode {
                        PowerMode::Quiet => WinPowerMode::BestPowerEfficiency,
                        PowerMode::Balance => WinPowerMode::Balanced,
                        PowerMode::Performance | PowerMode::Extreme | PowerMode::GodMode => WinPowerMode::BestPerformance,
                    };
                    power::set_windows_power_mode(target).map_err(explain)
                }
            },
            Cmd::CycleRefreshRate => {
                // Chỉ xử lý Fn+R khi dịch vụ Lenovo Hotkeys đã tắt hoặc không có trên máy
                if disabler::status(Software::FnKeys).is_ok_and(|s| s == Status::Enabled) {
                    Ok(())
                } else {
                    match display::refresh_rates() {
                        Ok((cur, all)) => {
                            let excluded = settings::excluded_refresh_rates();
                            if let Some(next_hz) = display::next_refresh_rate(&all, &excluded, cur) {
                                display::set_refresh_rate(next_hz).map_err(explain)
                            } else {
                                Ok(())
                            }
                        }
                        Err(e) => Err(explain(e)),
                    }
                }
            }
            Cmd::Ai(on) => ai::set_enabled(on)
                .and_then(|()| {
                    if on {
                        if let Some(w) = self.wmi.as_ref() {
                            ai::refresh_with(w, &mut self.op_list_cache).map(drop)
                        } else {
                            ai::refresh().map(drop)
                        }
                    } else {
                        ai::disable_if_needed().map(drop)
                    }
                })
                .map_err(explain),
            Cmd::Combo(id, value) => self.combo(&id, &value),
            Cmd::Toggle(id, on) => self.toggle(&id, on),
            Cmd::CustomSelect(label) => {
                if let (Some(e), Some(a)) = (self.custom.as_mut(), custom::Active::parse_label(&label)) {
                    e.select(a);
                    self.custom_note.clear();
                }
                Ok(())
            }
            Cmd::CustomTune(id, dir) => {
                if let Some(e) = self.custom.as_mut() {
                    e.tune(id as u32, dir);
                }
                Ok(())
            }
            Cmd::CustomFan(on) => {
                if let Some(e) = self.custom.as_mut() {
                    e.set_fan_full_speed(on);
                }
                Ok(())
            }
            Cmd::CustomReset => {
                if let Some(e) = self.custom.as_mut() {
                    e.reset_user();
                    self.custom_note.clear();
                }
                Ok(())
            }
            Cmd::CustomReload => {
                self.custom = None;
                self.custom_note.clear();
                self.ensure_custom();
                Ok(())
            }
            Cmd::CustomApply => self.apply_custom(),
            Cmd::DeviceInfoOpen => {
                self.device_info_due = true;
                Ok(())
            }
        };
        self.last_error = result.err().map(|e| format!("Error: {e}")).unwrap_or_default();
    }

    fn build_editor(w: &Wmi, info: &MachineInfo) -> Option<Editor> {
        if info.properties.god_mode_platform != Some(GodModePlatform::Legion) {
            return None;
        }
        let ranges = custom::read_ranges(w).ok().filter(|r| !r.is_empty())?;
        let defaults = custom::read_mode_defaults(w).unwrap_or_default();
        let lenovo = custom::lenovo_default(&ranges, &defaults, info.properties.supports_extreme_mode);
        let user = custom::load_user().unwrap_or_else(|| custom::current_preset(w, &ranges));
        Some(Editor::new(ranges, lenovo, Some(user), custom::load_active()))
    }

    fn ensure_custom(&mut self) {
        if self.custom.is_none() {
            let _ = self.ensure_wmi();
            if let (Some(w), Some(info)) = (self.wmi.as_ref(), self.info.as_ref()) {
                self.custom = Self::build_editor(w, info);
            }
        }
    }

    fn apply_custom(&mut self) -> Result<(), String> {
        let editor = self.custom.as_ref().ok_or("Custom mode data is not available on this device")?;
        custom::save(editor).map_err(|e| e.to_string())?;
        let cur = editor.current().clone();
        let ranges = editor.ranges.clone();
        let w = self.ensure_wmi().ok_or("WMI connection unavailable")?;
        if power::get_with(w).ok() != Some(PowerMode::GodMode) {
            self.custom_note = self.lang.pick([
                "Đã lưu. Thông số sẽ tự áp dụng khi chuyển sang chế độ Custom.",
                "Saved. It will be applied when Custom power mode is active.",
                "已保存，切换到自定义模式后生效。",
                "저장했습니다. 사용자 지정 모드로 바꾸면 적용됩니다.",
                "保存しました。カスタムモードに切り替えると適用されます。",
                "บันทึกแล้ว ค่าจะมีผลเมื่อใช้โหมดกำหนดเอง",
            ])
            .into();
            return Ok(());
        }
        let warnings = custom::apply(w, &cur, &ranges).map_err(explain)?;
        self.custom_note = if warnings.is_empty() {
            self.lang.pick(["Đã áp dụng.", "Applied.", "已应用。", "적용했습니다.", "適用しました。", "ใช้ค่าแล้ว"]).into()
        } else {
            self
                .lang
                .pick([
                    "Đã áp dụng. Máy này không hỗ trợ: {}",
                    "Applied. Not supported by this device: {}",
                    "已应用。此设备不支持：{}",
                    "적용했습니다. 이 장치에서 지원하지 않음: {}",
                    "適用しました。このデバイスでは非対応: {}",
                    "ใช้ค่าแล้ว อุปกรณ์นี้ไม่รองรับ: {}",
                ])
                .replace("{}", &warnings.join("; "))
        };
        Ok(())
    }

    /// Áp lại cấu hình Custom đã lưu khi vừa vào chế độ Custom. Trả về chế độ nguồn hiện tại để
    /// nơi gọi dùng lại, khỏi hỏi WMI lần nữa trong cùng một vòng.
    fn apply_saved_custom_on_entry(&mut self) -> Option<PowerMode> {
        let _ = self.ensure_wmi();
        let mode = self.wmi.as_ref().and_then(|w| power::get_with(w).ok());
        if mode != Some(PowerMode::GodMode) {
            self.custom_applied = false;
            return mode;
        }
        if self.custom_applied {
            return mode;
        }
        let Some((w, info)) = self.wmi.as_ref().zip(self.info.as_ref()) else { return mode };
        let Some(editor) = Self::build_editor(w, info) else { return mode };
        self.custom_applied = true;
        if let Err(e) = custom::apply(w, editor.current(), &editor.ranges) {
            self.last_error = format!("Custom mode: {}", explain(e));
        }
        mode
    }

    fn custom_snap(&self) -> Option<CustomSnap> {
        let e = self.custom.as_ref()?;
        let cur = e.current();
        let rows = e
            .ranges
            .iter()
            .filter_map(|r| {
                let info = custom::cap_info(r.id)?;
                let (title, description, warning) = custom_cap_tr(r.id, self.lang).unwrap_or((
                    info.title,
                    info.description,
                    info.warning,
                ));
                let v = cur.values.get(&r.id).copied().unwrap_or(r.default);
                Some(TuneSnap {
                    id: r.id as i32,
                    title,
                    description,
                    warning,
                    value_text: format!("{v} {}", info.unit),
                    can_dec: r.next(v, -1) != v,
                    can_inc: r.next(v, 1) != v,
                    changed: e.differs_from_lenovo(r.id),
                })
            })
            .collect();
        Some(CustomSnap {
            rows,
            locked: e.is_locked(),
            active: e.active.label().to_string(),
            fan_on: cur.fan_full_speed,
            note: self.custom_note.clone(),
        })
    }

    fn build_device_info(&mut self) -> DeviceInfoSnap {
        let lang = self.lang;
        let hw = self.hw(true).cloned().unwrap_or_default();
        let info = self.info.as_ref();

        let vendor = info.map_or("LENOVO", |i| i.vendor.as_str());
        let model = info.map_or("Legion", |i| i.model.as_str());
        let mtm = info.map_or(DASH, |i| i.machine_type.as_str());
        let bios = info
            .and_then(|i| i.bios_raw.as_deref())
            .filter(|s| !s.is_empty())
            .unwrap_or(DASH);
        let serial = if !hw.serial_number.is_empty() {
            hw.serial_number.clone()
        } else {
            info.map(|i| i.serial_number.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| DASH.to_string())
        };
        let serial_masked = if serial == DASH {
            DASH.to_string()
        } else {
            "*".repeat(serial.len().max(8))
        };

        let series = info.map(|i| i.series.label()).unwrap_or("").to_string();
        let generation = info
            .filter(|i| i.generation > 0)
            .map(|i| {
                lang.pick(["Thế hệ {n}", "Gen {n}", "第 {n} 代", "{n}세대", "第 {n} 世代", "รุ่นที่ {n}"])
                    .replace("{n}", &i.generation.to_string())
            })
            .unwrap_or_default();

        let modes = info
            .map(|i| &i.supported_power_modes)
            .filter(|m| !m.is_empty())
            .map(|m| {
                m.iter()
                    .map(|p| power_label_tr(*p, lang))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| DASH.to_string());

        let mut caps = Vec::new();
        if let Some(i) = info {
            if i.properties.supports_gsync {
                caps.push("G-Sync".to_string());
            }
            if i.properties.supports_igpu_mode {
                caps.push("iGPU Mode".to_string());
            }
            if i.properties.supports_ai_mode {
                caps.push("AI Mode".to_string());
            }
            if i.properties.supports_extreme_mode {
                caps.push("Extreme Mode".to_string());
            }
            if i.properties.god_mode_platform.is_some() {
                caps.push("Custom Mode (God Mode)".to_string());
            }
            if i.properties.supports_boot_logo_change {
                caps.push("Boot Logo Customization".to_string());
            }
            if i.legion_zone_version > 0 {
                caps.push(format!("Legion Zone v{}", i.legion_zone_version));
            }
        }
        if let Some(sup) = self.support {
            if sup.overdrive {
                caps.push("Screen Overdrive".to_string());
            }
            if sup.godmode_fnq {
                caps.push("Fn+Q Custom Mode Switching".to_string());
            }
            if sup.gpu_oc {
                caps.push("GPU Overclocking".to_string());
            }
        }

        let cpu_sub = if hw.cpu_cores > 0 && hw.cpu_threads > 0 {
            lang.pick([
                "{c} Nhân / {t} Luồng",
                "{c} Cores / {t} Threads",
                "{c} 核 / {t} 线程",
                "{c}코어 / {t}스레드",
                "{c} コア / {t} スレッド",
                "{c} คอร์ / {t} เธรด",
            ])
            .replace("{c}", &hw.cpu_cores.to_string())
            .replace("{t}", &hw.cpu_threads.to_string())
        } else {
            String::new()
        };

        let gpus = hw
            .gpus
            .iter()
            .map(|g| {
                let sub = if g.is_shared {
                    lang.pick([
                        "Chia sẻ / Động",
                        "Shared / Dynamic",
                        "共享 / 动态",
                        "공유 / 동적",
                        "共有 / 動的",
                        "ใช้ร่วม / ไดนามิก",
                    ]).to_string()
                } else if let Some(v) = g.vram_gb {
                    format!("{v:.1} GB")
                } else {
                    lang.pick(["Card đồ họa rời", "Dedicated GPU", "独立显卡", "외장 GPU", "専用 GPU", "การ์ดจอแยก"]).to_string()
                };
                (g.name.clone(), String::new(), sub)
            })
            .collect();

        let rams = hw
            .rams
            .iter()
            .map(|r| {
                let title = format!("{:.0} GB  {}", r.capacity_gb, r.generation);
                let right = if r.speed_mhz > 0 {
                    format!("{} MHz", r.speed_mhz)
                } else {
                    String::new()
                };
                let slot_str = lang
                    .pick(["Khe cắm {n}", "Slot {n}", "插槽 {n}", "슬롯 {n}", "スロット {n}", "สล็อต {n}"])
                    .replace("{n}", &r.slot.to_string());
                let sub = if r.manufacturer.is_empty() {
                    slot_str
                } else {
                    format!("{slot_str} • {}", r.manufacturer)
                };
                (title, right, sub)
            })
            .collect();

        let drives = hw
            .drives
            .iter()
            .map(|d| {
                let title = if d.label.is_empty() {
                    d.name.clone()
                } else {
                    format!("{} {}", d.name, d.label)
                };
                let usage = lang
                    .pick([
                        "{u} GB Đã dùng / {t} GB Tổng",
                        "{u} GB Used / {t} GB Total",
                        "已用 {u} GB / 共 {t} GB",
                        "{u} GB 사용 / 총 {t} GB",
                        "使用済み {u} GB / 合計 {t} GB",
                        "ใช้ไป {u} GB / ทั้งหมด {t} GB",
                    ])
                    .replace("{u}", &format!("{:.1}", d.used_gb))
                    .replace("{t}", &format!("{:.1}", d.total_gb));
                let frac = if d.total_gb > 0.0 {
                    (d.used_gb / d.total_gb).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };
                (title, usage, d.model.clone(), frac)
            })
            .collect();

        let displays = hw
            .displays
            .iter()
            .map(|m| {
                let title = lang
                    .pick(["Màn hình {n}: ", "Display {n}: ", "显示器 {n}：", "디스플레이 {n}: ", "ディスプレイ {n}: ", "จอภาพ {n}: "])
                    .replace("{n}", &m.index.to_string())
                    + &m.name;
                let sub = format!("{} × {}  @  {} Hz", m.width, m.height, m.hz);
                (title, String::new(), sub)
            })
            .collect();

        let nets = hw
            .networks
            .iter()
            .map(|n| (n.name.clone(), String::new(), n.mac.clone()))
            .collect();

        let (bat_charge, bat_health, bat_health_frac, bat_design, bat_full, bat_cycles, bat_date) =
            match battery::detail(self.dev.as_ref(), &mut self.rate_tracker) {
                Ok(d) => {
                    let h = d.health_percent().unwrap_or(0.0);
                    (
                        format!("{:.1}%", f64::from(d.percent)),
                        format!("{h:.1}%"),
                        (h / 100.0).clamp(0.0, 1.0) as f32,
                        format!("{:.1} Wh", f64::from(d.design_capacity_mwh) / 1000.0),
                        format!("{:.1} Wh", f64::from(d.full_charge_capacity_mwh) / 1000.0),
                        d.cycle_count.to_string(),
                        d.manufacture_date.unwrap_or_else(|| DASH.to_string()),
                    )
                }
                Err(_) => (
                    DASH.into(),
                    DASH.into(),
                    0.0,
                    DASH.into(),
                    DASH.into(),
                    DASH.into(),
                    DASH.into(),
                ),
            };

        DeviceInfoSnap {
            header: format!("{vendor} {model}").to_uppercase(),
            os: hw.os_name,
            serial,
            serial_masked,
            model: model.to_string(),
            mtm: mtm.to_string(),
            bios: bios.to_string(),
            series,
            generation,
            power_modes: modes,
            capabilities: caps.join(", "),
            cpu_name: hw.cpu_full_name,
            cpu_sub,
            gpus,
            rams,
            mb_name: if hw.motherboard_product.is_empty() {
                DASH.to_string()
            } else {
                hw.motherboard_product
            },
            mb_vendor: hw.motherboard_manufacturer,
            drives,
            displays,
            bat_charge,
            bat_health,
            bat_health_frac,
            bat_design,
            bat_full,
            bat_cycles,
            bat_date,
            nets,
        }
    }

    fn dev(&self) -> Result<&Device, String> {
        self.dev.as_ref().ok_or_else(|| "cannot open EnergyDrv driver".to_string())
    }

    fn combo(&mut self, id: &str, value: &str) -> Result<(), String> {
        let bad = || format!("invalid value '{value}' for {id}");
        match id {
            "lang" => {
                let l = Lang::from_name(value).ok_or_else(bad)?;
                settings::set_lang(l).map_err(|e| e.to_string())?;
                self.lang = l;
                self.settings_due = true;
                if self.hw_overview.is_some() {
                    self.device_info_due = true;
                }
                Ok(())
            }
            "autorun" => {
                let state = parse_autorun_label(value).ok_or_else(bad)?;
                autorun::set(state).map_err(explain)?;
                self.autorun = Some(autorun::state().unwrap_or(state));
                self.settings_due = true;
                Ok(())
            }
            "powersync" => {
                let m = parse_powersync_label(value).ok_or_else(bad)?;
                settings::set_power_sync_mode(m).map_err(|e| e.to_string())?;
                if m == PowerSyncMode::WindowsPowerMode
                    && let Some(cur) = self.wmi.as_ref().and_then(|w| power::get_with(w).ok())
                {
                    power::sync_windows_power_mode(cur);
                }
                self.settings_due = true;
                Ok(())
            }
            "powermode" => {
                let mode = parse_power_label(value).ok_or_else(bad)?;
                self.switch_power(mode)
            }
            "itsmode" => {
                let mode = parse_its_label(value).ok_or_else(bad)?;
                let ac = sysstat::battery().is_ok_and(|b| b.ac_online);
                its::set(self.dev()?, mode, ac).map_err(explain)?;
                self.its_geek_active = mode == ItsMode::Geek;
                Ok(())
            }
            "winpowermode" => {
                let mode = parse_win_power_label(value).ok_or_else(bad)?;
                power::set_windows_power_mode(mode).map_err(explain)
            }
            "hybridmode" => {
                let mode = parse_hybrid_label(value).ok_or_else(bad)?;
                let (gsync, igpu) = self
                    .info
                    .as_ref()
                    .map(|i| (i.properties.supports_gsync, i.properties.supports_igpu_mode))
                    .unwrap_or((false, false));
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                gamezone::hybrid_set(w, gsync, igpu, mode).map_err(explain)
            }
            "batterymode" => {
                let state: BatteryState = parse_battery_label(value).ok_or_else(bad)?;
                battery::set(self.dev()?, state).map(drop).map_err(explain)
            }
            "usb" => energy::usb_set(self.dev()?, parse_usb_label(value).ok_or_else(bad)?).map_err(explain),
            "kbd" => energy::kbd_set(self.dev()?, parse_kbd_label(value).ok_or_else(bad)?).map_err(explain),
            "refreshrate" => {
                let hz: u32 = value
                    .trim_end_matches("Hz")
                    .trim()
                    .parse()
                    .map_err(|_| bad())?;
                display::set_refresh_rate(hz).map_err(explain)
            }
            _ => Err(format!("unknown control {id}")),
        }
    }

    fn toggle(&mut self, id: &str, on: bool) -> Result<(), String> {
        let software = |sw: Software, key: &str, name: &str| -> Result<(), String> {
            settings::set_flag(key, on).map_err(|e| e.to_string())?;
            if on {
                let r = disabler::disable(sw).map_err(explain)?;
                if r.status == Status::Enabled {
                    return Err(format!("{name} may not have been disabled correctly"));
                }
                Ok(())
            } else {
                disabler::enable(sw).map_err(explain)
            }
        };
        let res = match id {
            "min-to-tray" => settings::set_flag(settings::MINIMIZE_TO_TRAY, on).map_err(|e| e.to_string()),
            "min-on-close" => settings::set_flag(settings::MINIMIZE_ON_CLOSE, on).map_err(|e| e.to_string()),
            "notify-all" => settings::set_flag(settings::NOTIFY_ALL, on).map_err(|e| e.to_string()),
            "dgpu" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                gamezone::deactivate_dgpu(w).map_err(explain)
            }
            "notify-power" => settings::set_flag(settings::NOTIFY_POWER, on).map_err(|e| e.to_string()),
            "notify-fnlock" => settings::set_flag(settings::NOTIFY_FNLOCK, on).map_err(|e| e.to_string()),
            "notify-mic" => settings::set_flag(settings::NOTIFY_MIC, on).map_err(|e| e.to_string()),
            "notify-touchpad" => settings::set_flag(settings::NOTIFY_TOUCHPAD, on).map_err(|e| e.to_string()),
            "notify-backlight" => settings::set_flag(settings::NOTIFY_BACKLIGHT, on).map_err(|e| e.to_string()),
            "reset-battery-timer" => settings::set_flag(settings::RESET_BATTERY_ON_REBOOT, on).map_err(|e| e.to_string()),
            "godmode-fnq" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                power::god_mode_fnq_set(w, on).map_err(explain)
            }
            "gpu-oc" => settings::set_flag(settings::GPU_OVERCLOCK_ENABLED, on).map_err(|e| e.to_string()),
            "disable-vantage" => software(Software::Vantage, settings::DISABLE_VANTAGE, "Lenovo Vantage and/or ImController"),
            "disable-legionzone" => software(Software::LegionZone, settings::DISABLE_LEGION_ZONE, "Legion Zone"),
            "disable-legionspace" => software(Software::LegionSpace, settings::DISABLE_LEGION_SPACE, "Legion Space"),
            "disable-fnkeys" => software(Software::FnKeys, settings::DISABLE_LENOVO_HOTKEYS, "Lenovo Hotkeys"),
            "nightcharge" => energy::night_charge_set(self.dev()?, on).map_err(explain),
            "chargethreshold" => {
                let cur = threshold::get().unwrap_or(ChargeThreshold { enabled: false, start: 75, stop: 80 });
                let target = ChargeThreshold::new(on, cur.start.min(98), cur.stop.max(cur.start + 1).min(99))
                    .map_err(explain)?;
                let ibm = threshold::open().map_err(explain)?;
                threshold::set(&ibm, target).map_err(explain)
            }
            "overdrive" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                gamezone::set_with(w, Feature::OverDrive, i32::from(on)).map_err(explain)
            }
            "logo" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                lighting::set(w, Light::Logo, i32::from(on)).map_err(explain)
            }
            "ports" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                lighting::set(w, Light::Ports, i32::from(on)).map_err(explain)
            }
            "touchpad" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                gamezone::set_with(w, Feature::TouchpadLock, i32::from(on)).map_err(explain)
            }
            "winkey" => {
                let w = self.ensure_wmi().ok_or("WMI unavailable")?;
                gamezone::set_with(w, Feature::WinKey, i32::from(on)).map_err(explain)
            }
            "fnlock" => {
                let series = self.info.as_ref().map(|i| i.series).ok_or("machine information unavailable")?;
                energy::fn_lock_set(self.dev()?, energy::fn_lock_translate(series, on)).map_err(explain)
            }
            _ if id.starts_with("exclude-hz-") => {
                let hz: u32 = id["exclude-hz-".len()..]
                    .parse()
                    .map_err(|_| format!("invalid refresh rate id {id}"))?;
                settings::set_refresh_rate_excluded(hz, on).map_err(|e| e.to_string())?;
                self.settings_due = true;
                // Nếu người dùng vừa loại trừ mức đang dùng và chỉ còn 1 mức khả dụng (ví dụ giữ cố định 144 Hz), tự chuyển sang mức đó luôn
                if on
                    && let Ok((cur, all)) = display::refresh_rates()
                    && cur == hz
                {
                    let excluded = settings::excluded_refresh_rates();
                    if let Some(next_hz) = display::next_refresh_rate(&all, &excluded, cur) {
                        let _ = display::set_refresh_rate(next_hz);
                    }
                }
                Ok(())
            }
            _ => Err(format!("unknown control {id}")),
        };
        if matches!(
            id,
            "min-to-tray"
                | "min-on-close"
                | "reset-battery-timer"
                | "godmode-fnq"
                | "disable-vantage"
                | "disable-legionzone"
                | "disable-legionspace"
                | "disable-fnkeys"
        ) {
            self.settings_due = true;
        }
        res
    }

    /// Xử lý nền nhẹ khi cửa sổ đang ẩn dưới System Tray (chỉ kiểm tra AI Engine và Custom Mode).
    fn background_tick(&mut self) {
        self.apply_saved_custom_on_entry();
        if self.info.as_ref().is_some_and(|i| i.properties.supports_ai_mode) && ai::is_enabled() {
            let _ = self.ensure_wmi();
            if let Some(w) = self.wmi.as_ref() {
                let _ = ai::refresh_with(w, &mut self.op_list_cache);
            }
        }
    }

    fn snapshot(&mut self) -> Snapshot {
        let lang = self.lang;
        if self.dev.is_none() {
            self.dev = battery::open().ok();
        }
        let _ = self.ensure_wmi();
        if self.info.is_none() {
            self.info = self.wmi.as_ref().and_then(|w| compat::detect_with(w).ok());
        }

        // AI Engine: chỉ kiểm tra mỗi ITEMS_EVERY vòng (10 giây) hoặc khi vừa thao tác, dùng lại kết nối WMI.
        // Thẻ điều khiển và AI chỉ thuộc trang Dashboard: ở trang Pin/Settings không tốn hàng chục truy vấn WMI.
        let _ = self.hw(false);
        let ai_on = ai::is_enabled(); // đọc file một lần mỗi vòng
        let items_tick = self.items_due || self.tick.is_multiple_of(ITEMS_EVERY);
        let check_items = items_tick && self.page == 0;
        self.items_due = false; // mọi lệnh kế tiếp (đổi trang, đổi cài đặt...) tự bật lại
        if check_items
            && self.last_error.is_empty()
            && self.info.as_ref().is_some_and(|i| i.properties.supports_ai_mode)
            && ai_on
            && let Some(w) = self.wmi.as_ref()
            && let Err(e) = ai::refresh_with(w, &mut self.op_list_cache)
        {
            self.last_error = format!("AI: {}", explain(e));
        }

        let power_mode = self.apply_saved_custom_on_entry();

        let mut problems = Vec::new();
        if !self.last_error.is_empty() {
            problems.push(self.last_error.clone());
        }

        // Chỉ đọc cảm biến WMI GameZone khi đang ở trang Dashboard (page == 0) và máy thuộc nhóm Gaming.
        let readings = if self.page == 0 && self.gaming() {
            match self.wmi.as_ref() {
                Some(w) => {
                    if self.profile.is_none() {
                        self.profile = fan::detect(w).ok();
                        if let Some(p) = self.profile {
                            self.fan_max = fan::max_speeds(w, p).unwrap_or((0, 0));
                        }
                    }
                    match self.profile.map(|p| fan::read(w, p)) {
                        Some(Ok(x)) => Some(x),
                        Some(Err(e)) => {
                            problems.push(format!("sensors: {}", explain(e)));
                            self.wmi = None; // kết nối WMI lỗi -> mở lại ở vòng sau
                            None
                        }
                        None => {
                            problems.push("sensors: no fan profile detected".into());
                            None
                        }
                    }
                }
                None => {
                    problems.push("WMI: connection unavailable (run as Administrator)".into());
                    None
                }
            }
        } else {
            None
        };

        let cpu_util = if self.page == 0 { self.cpu.sample() } else { None };
        let mem = if self.page == 0 { sysstat::memory().ok() } else { None };
        let bat = sysstat::battery().ok();
        let now = self.started.elapsed().as_secs_f64();
        if let Some((p, ac)) = bat.and_then(|b| b.percent.map(|p| (p, b.ac_online))) {
            self.history.push_percent(now, p, ac);
        }

        let (cpu_temp, ec_gpu_temp, pch_temp) = readings.map_or((-1, -1, -1), |x| (x.cpu_temp, x.gpu_temp, x.pch_temp));
        let (cpu_fan, gpu_fan) = readings.map_or((-1, -1), |x| (x.cpu_fan_rpm, x.gpu_fan_rpm));

        // Trạng thái card rời lấy từ Windows (không đánh thức card); chỉ khi card đang thức mới hỏi NVAPI % tải
        // và nhiệt độ, như bản C# bỏ qua NVAPI khi card ở GC6/GcOff. Nhiệt độ ưu tiên NVAPI rồi tới EC.
        let dgpu_state = if self.page == 0 { sysstat::nvidia_gpu_awake() } else { None };
        let nv_gpu = gpu_stats_if_awake(dgpu_state);
        let gpu_temp = nv_gpu.temp_c.unwrap_or(ec_gpu_temp);
        let gpu_util = nv_gpu.utilization;
        let dgpu_awake = dgpu_state == Some(true);

        // Bảng cảm biến gộp gọn 3 phần (CPU, GPU, System), đồng bộ 3 dòng mỗi cột.
        let mut sys_rows = vec![row(
            "RAM",
            mem.map_or_else(|| DASH.to_string(), |m| format!("{} ({}%)", ram_text(m.used_gb, m.total_gb), m.load_percent)),
            mem.map_or(0.0, |m| m.load_percent as f32 / 100.0),
        )];
        if pch_temp >= 0 {
            sys_rows.push(row(
                lang.pick(["Nhiệt độ PCH", "PCH Temp", "PCH 温度", "PCH 온도", "PCH 温度", "อุณหภูมิ PCH"]),
                temp(pch_temp),
                fraction(pch_temp, 100),
            ));
        }
        sys_rows.push(row(
            lang.pick(["Pin", "Battery", "电池", "배터리", "バッテリー", "แบตเตอรี่"]),
            match bat {
                Some(b) => {
                    let st = if b.ac_online && b.charging {
                        lang.pick(["Đang sạc", "Charging", "充电中", "충전 중", "充電中", "กำลังชาร์จ"])
                    } else if b.ac_online {
                        "AC"
                    } else {
                        lang.pick(["Dùng pin", "Battery", "使用电池", "배터리 사용", "バッテリー使用", "ใช้แบตเตอรี่"])
                    };
                    format!("{} · {st}", percent(b.percent.map(u32::from)))
                }
                None => DASH.to_string(),
            },
            bat.and_then(|b| b.percent).map_or(0.0, |p| f32::from(p) / 100.0),
        ));

        let sensor_sections = vec![
            SectionSnap {
                title: "CPU",
                subtitle: self.cpu_name.clone(),
                rows: vec![
                    row(
                        lang.pick(["Sử dụng", "Utilization", "使用率", "사용률", "使用率", "การใช้งาน"]),
                        percent(cpu_util),
                        cpu_util.map_or(0.0, |p| p as f32 / 100.0),
                    ),
                    row(lang.pick(["Nhiệt độ", "Temperature", "温度", "온도", "温度", "อุณหภูมิ"]), temp(cpu_temp), fraction(cpu_temp, 100)),
                    row(
                        lang.pick(["Tốc độ quạt", "Fan Speed", "风扇转速", "팬 속도", "ファン速度", "ความเร็วพัดลม"]),
                        rpm(cpu_fan),
                        fraction(cpu_fan, self.fan_max.0),
                    ),
                ],
            },
            SectionSnap {
                title: "GPU",
                subtitle: self.gpu_name.clone(),
                rows: vec![
                    row(
                        lang.pick(["Sử dụng", "Utilization", "使用率", "사용률", "使用率", "การใช้งาน"]),
                        percent(gpu_util),
                        gpu_util.map_or(0.0, |p| p as f32 / 100.0),
                    ),
                    row(lang.pick(["Nhiệt độ", "Temperature", "温度", "온도", "温度", "อุณหภูมิ"]), temp(gpu_temp), fraction(gpu_temp, 100)),
                    row(
                        lang.pick(["Tốc độ quạt", "Fan Speed", "风扇转速", "팬 속도", "ファン速度", "ความเร็วพัดลม"]),
                        rpm(gpu_fan),
                        fraction(gpu_fan, self.fan_max.1),
                    ),
                ],
            },
            SectionSnap {
                title: lang.pick(["Hệ thống", "System", "系统", "시스템", "システム", "ระบบ"]),
                subtitle: lang.pick([
                    "Bộ nhớ & Bo mạch",
                    "Memory & Board",
                    "内存与主板",
                    "메모리 및 메인보드",
                    "メモリとマザーボード",
                    "หน่วยความจำและเมนบอร์ด",
                ]).into(),
                rows: sys_rows,
            },
        ];

        // Trang Battery (page == 1): đọc chi tiết IOCTL từ driver pin Windows + Lenovo EnergyDrv.
        let mut battery_health = 0.0_f32;
        let (battery_percent, battery_status, battery_warning, battery_rows) = if self.page == 1 {
            match battery::detail(self.dev.as_ref(), &mut self.rate_tracker) {
                Ok(d) => {
                    let adapter = self
                        .wmi
                        .as_ref()
                        .map_or(AdapterStatus::Connected, power::adapter_status_with);
                    let mut warns = Vec::new();
                    if d.is_low_battery {
                        warns.push(lang.pick([
                            "Pin yếu",
                            "Battery level low",
                            "电量不足",
                            "배터리 부족",
                            "バッテリー残量が少なくなっています",
                            "แบตเตอรี่อ่อน",
                        ]));
                    }
                    if adapter == AdapterStatus::ConnectedLowWattage {
                        warns.push(lang.pick([
                            "Đang cắm bộ sạc công suất thấp",
                            "Low wattage charger connected",
                            "已连接低功率充电器",
                            "저전력 충전기 연결됨",
                            "低出力の充電器を接続中",
                            "เสียบที่ชาร์จกำลังไฟต่ำอยู่",
                        ]));
                    }
                    if let Some(rate) = d.rate_mw {
                        self.history.push_rate(now, rate);
                    }
                    battery_health = d.health_percent().map_or(0.0, |h| (h / 100.0).clamp(0.0, 1.0) as f32);
                    (
                        format!("{}%", d.percent),
                        battery_status_line(&d, lang),
                        warns.join(" · "),
                        Some(build_battery_rows(&d, lang)),
                    )
                }
                Err(_) => plain_battery(bat.map(|b| (b.percent, b.ac_online, b.charging)), lang),
            }
        } else {
            plain_battery(bat.map(|b| (b.percent, b.ac_online, b.charging)), lang)
        };

        if self.support.is_none() || (self.support_without_info && self.info.is_some()) {
            self.support_without_info = self.info.is_none();
            let sup = detect_support(self.wmi.as_ref(), self.dev.as_ref(), self.info.as_ref());
            // Chỉ lưu khi đã dò được thật (có kết nối) và khác lần trước, để lần mở sau dựng đúng bố cục ngay.
            if self.wmi.is_some() && settings::layout_cache() != Some(sup.to_mask()) {
                let _ = settings::set_layout_cache(sup.to_mask());
            }
            self.support = Some(sup);
        }
        let sup = self.support.unwrap_or_default();

        let ac_online = bat.is_some_and(|b| b.ac_online);
        if !ac_online {
            self.its_geek_active = false;
        }
        let groups = if check_items {
            Some(build_groups(
                lang,
                self.wmi.as_ref(),
                self.dev.as_ref(),
                self.info.as_ref(),
                &sup,
                dgpu_awake,
                power_mode,
                self.its_geek_active,
                ac_online,
                false,
            ))
        } else {
            None
        };

        // Chỉ truy vấn schtasks / dịch vụ nền (Settings) khi mở trang Settings hoặc vừa sửa cài đặt.
        let settings_items = (self.settings_due || (self.page == 2 && items_tick)).then(|| {
            self.settings_due = false;
            let ar = self.autorun_state();
            let status = |sw| disabler::status(sw).ok();
            build_settings(
                lang,
                self.wmi.as_ref(),
                &sup,
                ar,
                settings::flag(settings::MINIMIZE_TO_TRAY, true),
                settings::flag(settings::MINIMIZE_ON_CLOSE, true),
                status(Software::Vantage),
                status(Software::LegionZone),
                status(Software::LegionSpace),
                status(Software::FnKeys),
            )
        });
        let device_info = self.device_info_due.then(|| {
            self.device_info_due = false;
            self.build_device_info()
        });
        self.tick = self.tick.wrapping_add(1);
        let battery_chart = if battery_rows.is_some() { self.history.chart(now) } else { None };

        Snapshot {
            lang,
            custom: self.custom_snap(),
            device_info,
            settings_items,
            model: self.info.as_ref().map_or_else(|| "Lenovo".to_string(), |i| i.model.clone()),
            status: problems.join(" · "),
            notice: String::new(),
            ai_enabled: ai_on,
            sensor_sections,
            groups,
            battery_percent,
            battery_status,
            battery_warning,
            battery_rows,
            battery_health,
            battery_chart,
        }
    }
}

// ---- Chuyển Snapshot sang kiểu Slint (chạy trong luồng UI) ----

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// Đưa biểu đồ pin vào giao diện; `None` (chưa đủ dữ liệu) trả biểu đồ về trạng thái trống.
fn apply_battery_chart(ui: &AppWindow, chart: Option<&Chart>, lang: Lang) {
    let (line, area, spark) = chart.map_or_else(Default::default, |c| (c.line.clone(), c.area.clone(), c.spark.clone()));
    ui.set_battery_chart_line(line.into());
    ui.set_battery_chart_area(area.into());
    ui.set_battery_spark(spark.into());
    ui.set_battery_plug_x(chart.and_then(|c| c.plug_x).unwrap_or(-1.0));
    ui.set_battery_last_y(chart.map_or(-1.0, |c| c.last_y));
    let axis = chart.map_or([100, 85, 70], |c| c.axis);
    ui.set_battery_axis_top(axis[0].to_string().into());
    ui.set_battery_axis_mid(axis[1].to_string().into());
    ui.set_battery_axis_bottom(axis[2].to_string().into());
    ui.set_battery_summary(chart.map_or_else(String::new, |c| chart_summary(c.used, c.avg_w, lang)).into());
}

fn to_items(v: Vec<ItemSnap>) -> ModelRc<Item> {
    model(
        v.into_iter()
            .map(|i| Item {
                id: i.id.into(),
                icon: i.icon.into(),
                title: i.title.into(),
                message: i.message.into(),
                hint: i.hint.into(),
                kind: i.kind,
                options: model(i.options.into_iter().map(Into::into).collect()),
                value: i.value.into(),
                on: i.on,
            })
            .collect(),
    )
}

fn to_sub_items(v: Vec<(String, String, String)>) -> ModelRc<SubItem> {
    model(
        v.into_iter()
            .map(|(title, right, sub)| SubItem {
                title: title.into(),
                right: right.into(),
                sub: sub.into(),
            })
            .collect(),
    )
}

fn push(ui: &AppWindow, s: Snapshot) {
    let l = ui.global::<L>();
    l.set_lang(s.lang as i32);
    ui.set_model_name(s.model.into());
    ui.set_status(s.status.into());
    ui.set_device_notice(s.notice.into());
    ui.set_ai_enabled(s.ai_enabled);
    ui.set_battery_percent(s.battery_percent.trim_end_matches('%').into());
    ui.set_battery_status(s.battery_status.into());
    ui.set_battery_warning(s.battery_warning.into());
    if let Some(rows) = s.battery_rows {
        ui.set_battery_rows(model(
            rows.into_iter()
                .map(|(title, message, value)| {
                    let (number, unit) = split_unit(&value);
                    InfoRow {
                        title: title.into(),
                        message: message.into(),
                        value: number.into(),
                        unit: unit.into(),
                    }
                })
                .collect(),
        ));
        ui.set_battery_health(s.battery_health);
        apply_battery_chart(ui, s.battery_chart.as_ref(), s.lang);
    }
    ui.set_sensor_sections(model(
        s.sensor_sections
            .into_iter()
            .map(|sec| SectionData {
                title: sec.title.into(),
                subtitle: sec.subtitle.into(),
                rows: model(
                    sec.rows
                        .into_iter()
                        .map(|r| SensorRow {
                            label: r.label.into(),
                            value: r.value.into(),
                            fraction: r.fraction,
                        })
                        .collect(),
                ),
            })
            .collect(),
    ));
    if let Some(c) = s.custom {
        ui.set_custom_rows(model(
            c.rows
                .into_iter()
                .map(|r| TuneRow {
                    id: r.id,
                    title: r.title.into(),
                    description: r.description.into(),
                    warning: r.warning.into(),
                    value_text: r.value_text.into(),
                    can_dec: r.can_dec,
                    can_inc: r.can_inc,
                    changed: r.changed,
                })
                .collect(),
        ));
        ui.set_custom_locked(c.locked);
        ui.set_custom_active(c.active.into());
        ui.set_custom_fan_on(c.fan_on);
        ui.set_custom_note(c.note.into());
    }
    if let Some(d) = s.device_info {
        ui.set_device_info(DeviceInfoData {
            header: d.header.into(),
            os: d.os.into(),
            serial: d.serial.into(),
            serial_masked: d.serial_masked.into(),
            model: d.model.into(),
            mtm: d.mtm.into(),
            bios: d.bios.into(),
            series: d.series.into(),
            generation: d.generation.into(),
            power_modes: d.power_modes.into(),
            capabilities: d.capabilities.into(),
            cpu_name: d.cpu_name.into(),
            cpu_sub: d.cpu_sub.into(),
            gpus: to_sub_items(d.gpus),
            rams: to_sub_items(d.rams),
            mb_name: d.mb_name.into(),
            mb_vendor: d.mb_vendor.into(),
            drives: model(
                d.drives
                    .into_iter()
                    .map(|(title, usage, m, fraction)| DriveItem {
                        title: title.into(),
                        usage: usage.into(),
                        model: m.into(),
                        fraction,
                    })
                    .collect(),
            ),
            displays: to_sub_items(d.displays),
            bat_charge: d.bat_charge.into(),
            bat_health: d.bat_health.into(),
            bat_health_frac: d.bat_health_frac,
            bat_design: d.bat_design.into(),
            bat_full: d.bat_full.into(),
            bat_cycles: d.bat_cycles.into(),
            bat_date: d.bat_date.into(),
            nets: to_sub_items(d.nets),
        });
    }
    if let Some([app, power_settings, smartkeys, software, notify_items, about]) = s.settings_items {
        ui.set_settings_about_items(to_items(about));
        ui.set_settings_notify_items(to_items(notify_items));
        ui.set_settings_app_items(to_items(app));
        ui.set_settings_power_items(to_items(power_settings));
        ui.set_settings_smartkey_items(to_items(smartkeys));
        ui.set_settings_software_items(to_items(software));
    }
    if let Some([power, graphics, display, other]) = s.groups {
        ui.set_power_items(to_items(power));
        ui.set_graphics_items(to_items(graphics));
        ui.set_display_items(to_items(display));
        ui.set_other_items(to_items(other));
    }
}

fn hide_window_to_tray(ui: &AppWindow, tx: &mpsc::Sender<Cmd>) {
    let _ = tx.send(Cmd::SetVisible(false));
    let _ = ui.hide();
    tray::trim_working_set();
}

fn center_window(ui: &AppWindow) {
    let win = ui.window();
    let sz = win.size();
    if let Some((x, y)) = tray::centered_window_pos(sz.width, sz.height, win.scale_factor()) {
        win.set_position(slint::PhysicalPosition::new(x, y));
    }
}

fn schedule_center(ui: &AppWindow) {
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(30), move || {
        if let Some(ui) = weak.upgrade() {
            center_window(&ui);
        }
    });
}

fn show_window_from_tray(ui: &AppWindow, tx: &mpsc::Sender<Cmd>) {
    center_window(ui);
    let _ = ui.show();
    ui.window().set_minimized(false);
    center_window(ui);
    schedule_center(ui);
    let _ = tx.send(Cmd::SetVisible(true));
}

/// Khung hình đầu tiên không cần chạm phần cứng: nhãn và bố cục hiện ngay, số liệu là "-" rồi được điền dần.
fn skeleton(lang: Lang) -> Snapshot {
    let sensors = |title: &'static str, subtitle: String, labels: Vec<&'static str>| SectionSnap {
        title,
        subtitle,
        rows: labels.into_iter().map(|l| row(l, DASH, 0.0)).collect(),
    };
    let (util, temp_l, fan) = (
        lang.pick(["Sử dụng", "Utilization", "使用率", "사용률", "使用率", "การใช้งาน"]),
        lang.pick(["Nhiệt độ", "Temperature", "温度", "온도", "温度", "อุณหภูมิ"]),
        lang.pick(["Tốc độ quạt", "Fan Speed", "风扇转速", "팬 속도", "ファン速度", "ความเร็วพัดลม"]),
    );
    // Nhãn trang Pin lấy từ chính hàm dựng hàng thật; chỉ thay giá trị bằng "-".
    let blank = BatteryDetail {
        ac_online: false,
        is_charging: false,
        is_low_battery: false,
        percent: 0,
        life_remaining_secs: None,
        rate_mw: Some(0),
        min_rate_mw: Some(0),
        max_rate_mw: Some(0),
        current_capacity_mwh: 0,
        full_charge_capacity_mwh: 0,
        design_capacity_mwh: 0,
        cycle_count: 0,
        temperature_c: Some(0.0),
        manufacture_date: Some(String::new()),
        first_use_date: Some(String::new()),
    };
    Snapshot {
        lang,
        model: "Lenovo".into(),
        sensor_sections: vec![
            sensors("CPU", String::new(), vec![util, temp_l, fan]),
            sensors("GPU", String::new(), vec![util, temp_l, fan]),
            sensors(lang.pick(["Hệ thống", "System", "系统", "시스템", "システム", "ระบบ"]), lang.pick([
                "Bộ nhớ & Bo mạch",
                "Memory & Board",
                "内存与主板",
                "메모리 및 메인보드",
                "メモリとマザーボード",
                "หน่วยความจำและเมนบอร์ด",
            ]).into(), vec!["RAM", lang.pick([
                "Pin",
                "Battery",
                "电池",
                "배터리",
                "バッテリー",
                "แบตเตอรี่",
            ])]),
        ],
        groups: Some(build_groups(lang, None, None, None, &Support::placeholder(), false, None, false, false, true)),
        battery_percent: DASH.into(),
        battery_status: DASH.into(),
        battery_rows: Some(build_battery_rows(&blank, lang).into_iter().map(|(t, m, _)| (t, m, DASH.to_string())).collect()),
        ..Default::default()
    }
}

fn run_worker(rx: mpsc::Receiver<Cmd>, tx: mpsc::Sender<Cmd>, ui: slint::Weak<AppWindow>, start_visible: bool) {
    if start_visible {
        let lang = settings::lang();
        let _ = slint::invoke_from_event_loop({
            let ui = ui.clone();
            move || {
                if let Some(ui) = ui.upgrade() {
                    push(&ui, skeleton(lang));
                }
            }
        });
    }
    // Đọc phần cứng (CPU/GPU/RAM/ổ đĩa...) ở luồng nền ngay từ đầu để hộp "Về thiết bị" mở là có sẵn.
    let (hw_tx, hw_rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = hw_tx.send(sysstat::hardware_overview());
    });
    // Autorun cần chạy PowerShell nên cũng đọc nền; khởi động ẩn thì để đến khi mở Cài đặt mới đọc.
    let autorun_rx = start_visible.then(|| {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(autorun::state().unwrap_or(AutorunState::Disabled));
        });
        rx
    });
    let mut w = Worker::new(start_visible, Some(hw_rx), autorun_rx);
    if start_visible {
        // Đẩy khung hình đầu tiên ngay lập tức trước khi chạy các tác vụ kiểm tra dịch vụ nền.
        w.settings_due = false;
        let snap = w.snapshot();
        w.settings_due = true;
        let _ = slint::invoke_from_event_loop({
            let ui = ui.clone();
            move || {
                if let Some(ui) = ui.upgrade() {
                    push(&ui, snap);
                }
            }
        });
        // Bấm vào thẻ lúc giao diện còn là khung tạm (giá trị "-") thì bỏ: thẻ chưa có giá trị thật để ghi.
        // Các lệnh khác (đổi trang, ẩn/hiện...) giữ lại.
        let early: Vec<Cmd> = rx.try_iter().collect();
        for c in early {
            if !matches!(c, Cmd::Combo(..) | Cmd::Toggle(..) | Cmd::Ai(_)) {
                let _ = tx.send(c);
            }
        }
    } else {
        tray::trim_working_set();
    }
    // Chỉ chặn phần mềm Lenovo trên máy gaming: máy ITS (ThinkBook, IdeaPad...) chưa được app xử lý phím.
    if w.gaming() {
        w.last_error = Worker::enforce_software_flags();
    }

    loop {
        let timeout = if w.visible { POLL } else { IDLE_POLL };
        match rx.recv_timeout(timeout) {
            Ok(Cmd::Tooltip) => {
                w.show_tooltip();
                continue;
            }
            Ok(cmd) => w.apply(cmd),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !w.visible {
            w.background_tick();
            continue;
        }
        let snap = w.snapshot();
        let sent = slint::invoke_from_event_loop({
            let ui = ui.clone();
            move || {
                if let Some(ui) = ui.upgrade() {
                    push(&ui, snap);
                }
            }
        });
        if sent.is_err() {
            return;
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    let Some(_instance) = tray::acquire_single_instance(!start_minimized, settings::lang()) else {
        return Ok(());
    };
    let ui = AppWindow::new()?;
    ui.global::<L>().set_fonts(model(Lang::ALL.map(|l| l.font().into()).to_vec()));
    ui.window().set_size(slint::LogicalSize::new(980.0, 720.0));
    ui.set_app_title(lenovo_toolkit::app_title().into());
    let (tx, rx) = mpsc::channel::<Cmd>();

    ui.on_page_changed({
        let tx = tx.clone();
        move |p| {
            let _ = tx.send(Cmd::SetPage(p));
        }
    });
    ui.on_combo({
        let tx = tx.clone();
        move |id, value| {
            let _ = tx.send(Cmd::Combo(id.to_string(), value.to_string()));
        }
    });
    ui.on_toggle({
        let tx = tx.clone();
        move |id, on| {
            let _ = tx.send(Cmd::Toggle(id.to_string(), on));
        }
    });
    ui.on_set_ai({
        let tx = tx.clone();
        move |on| {
            let _ = tx.send(Cmd::Ai(on));
        }
    });
    ui.on_custom_select({
        let tx = tx.clone();
        move |label| {
            let _ = tx.send(Cmd::CustomSelect(label.to_string()));
        }
    });
    ui.on_custom_tune({
        let tx = tx.clone();
        move |id, dir| {
            let _ = tx.send(Cmd::CustomTune(id, dir));
        }
    });
    ui.on_custom_fan({
        let tx = tx.clone();
        move |on| {
            let _ = tx.send(Cmd::CustomFan(on));
        }
    });
    ui.on_custom_apply({
        let tx = tx.clone();
        move || {
            let _ = tx.send(Cmd::CustomApply);
        }
    });
    ui.on_custom_reset({
        let tx = tx.clone();
        move || {
            let _ = tx.send(Cmd::CustomReset);
        }
    });
    ui.on_custom_open({
        let tx = tx.clone();
        move || {
            let _ = tx.send(Cmd::CustomReload);
        }
    });
    ui.on_device_info_open({
        let tx = tx.clone();
        move || {
            let _ = tx.send(Cmd::DeviceInfoOpen);
        }
    });

    // Bấm nút X: nếu bật MinimizeOnClose (mặc định bật) thì ẩn xuống System Tray và thu hồi RAM.
    ui.window().on_close_requested({
        let weak = ui.as_weak();
        let tx = tx.clone();
        move || {
            if settings::flag(settings::MINIMIZE_ON_CLOSE, true) {
                if let Some(ui) = weak.upgrade() {
                    hide_window_to_tray(&ui, &tx);
                }
                CloseRequestResponse::KeepWindowShown
            } else {
                let _ = slint::quit_event_loop();
                CloseRequestResponse::HideWindow
            }
        }
    });

    // Khởi tạo biểu tượng System Tray Win32
    tray::spawn_tray({
        let weak = ui.as_weak();
        let tx = tx.clone();
        move |ev| match ev {
            TrayEvent::Open => {
                let weak = weak.clone();
                let tx = tx.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        show_window_from_tray(&ui, &tx);
                    }
                });
            }
            TrayEvent::SetPower(mode) => {
                let _ = tx.send(Cmd::QuickPower(mode));
            }
            TrayEvent::Hover => {
                let _ = tx.send(Cmd::Tooltip);
            }
            TrayEvent::OpenPage(page) => {
                let weak = weak.clone();
                let tx = tx.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        show_window_from_tray(&ui, &tx);
                        ui.set_page(page);
                        let _ = tx.send(Cmd::SetPage(page));
                    }
                });
            }
            TrayEvent::Quit => {
                let _ = slint::quit_event_loop();
            }
        }
    });

    // Fn+Q do firmware xử lý và báo qua WMI: làm mới trạng thái ngay khi có sự kiện.
    let _events = EventListener::start(Source::SmartFanMode, {
        let tx = tx.clone();
        move |_, mode| {
            let _ = tx.send(Cmd::Refresh);
            if let Some(m) = mode {
                notify(lenovo_toolkit::power_toast(m, settings::lang()));
            }
        }
    })
    .ok();

    // Fn+F9 (mở ứng dụng) và Fn+R (đổi tần số quét màn hình) qua WMI LENOVO_UTILITY_EVENT.
    let _utility_events = UtilityEventListener::start({
        let weak = ui.as_weak();
        let tx = tx.clone();
        move |key| match key {
            SpecialKey::FnF9 => {
                let weak = weak.clone();
                let tx = tx.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        show_window_from_tray(&ui, &tx);
                    }
                });
            }
            SpecialKey::FnR => {
                let _ = tx.send(Cmd::CycleRefreshRate);
            }
            other => {
                if let Some(toast) = lenovo_toolkit::key_toast(other, settings::lang()) {
                    notify(toast);
                }
            }
        }
    })
    .ok();

    // Fn+F4 (mic), Fn+F10 (touchpad), Fn+Space (đèn bàn phím) đến từ driver EnergyDrv như bản gốc (DriverKeyListener).
    // Fn+Q đã có sự kiện WMI ở trên nên bỏ qua ở đây.
    let _driver_keys = KeyListener::start(|_, keys| {
        for key in keys {
            match key {
                Key::FnF4 => {
                    // COM cần luồng riêng; không chặn luồng đọc driver.
                    thread::spawn(|| {
                        if let Ok(Some(on)) = audio::toggle_microphone() {
                            notify(lenovo_toolkit::mic_toast(on, settings::lang()));
                        }
                    });
                }
                Key::FnF10 => {
                    thread::spawn(|| {
                        // Trạng thái khóa touchpad lấy từ WMI GameZone (GetTPStatus) như bản gốc, không phải registry.
                        if let Ok(status) = gamezone::get(Feature::TouchpadLock) {
                            notify(lenovo_toolkit::touchpad_toast(lenovo_toolkit::touchpad_on(status), settings::lang()));
                        }
                    });
                }
                Key::FnSpace => {
                    thread::spawn(|| {
                        let lang = settings::lang();
                        if let Ok(level) = battery::open().and_then(|d| energy::kbd_get(&d)) {
                            notify(lenovo_toolkit::backlight_toast(level, kbd_label_tr(level, lang), lang));
                        }
                    });
                }
                Key::FnQ | Key::FnF8 => {}
            }
        }
    })
    .ok();

    // Thu nhỏ xuống khay ngay khi cửa sổ bị thu nhỏ: kiểm tra 4 lần/giây ở luồng giao diện (chỉ một lệnh đọc
    // cờ trên đường nhanh), thay cho việc đợi vòng đọc cảm biến 2 giây rồi mới ẩn, lúc đó nút đã kịp nằm trên taskbar.
    let minimize_timer = slint::Timer::default();
    minimize_timer.start(slint::TimerMode::Repeated, Duration::from_millis(250), {
        let weak = ui.as_weak();
        let tx = tx.clone();
        move || {
            if let Some(ui) = weak.upgrade()
                && ui.window().is_visible()
                && ui.window().is_minimized()
                && settings::flag(settings::MINIMIZE_TO_TRAY, true)
            {
                hide_window_to_tray(&ui, &tx);
            }
        }
    });

    let weak = ui.as_weak();
    thread::spawn(move || run_worker(rx, tx, weak, !start_minimized));

    // Nếu khởi động thường thì mở cửa sổ; nếu `--minimized` (Autorun) thì ẩn hoàn toàn dưới System Tray.
    if !start_minimized {
        center_window(&ui);
        ui.show()?;
        schedule_center(&ui);
    } else {
        tray::trim_working_set();
    }

    slint::run_event_loop_until_quit()
}
