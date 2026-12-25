//! Logic thuần của giao diện (nhãn hiển thị, định dạng), tách khỏi `main.rs` để test không bị dính
//! manifest `requireAdministrator` của file chạy. Nhãn lấy từ Resource.resx của bản gốc.

// Khay hệ thống nằm trong lib để test (kể cả đo kích thước tooltip) chạy được: bin có manifest admin nên `test = false`.
pub mod history;
pub mod icons;
pub mod tray;

use icons::IconKind;
use lenovo_toolkit_core::autorun::AutorunState;
use lenovo_toolkit_core::battery::{BatteryDetail, BatteryState};
use lenovo_toolkit_core::energy::AlwaysOnUsb;
use lenovo_toolkit_core::events::SpecialKey;
use lenovo_toolkit_core::gamezone::HybridMode;
use lenovo_toolkit_core::its::ItsMode;
use lenovo_toolkit_core::power::{PowerMode, WinPowerMode};
use lenovo_toolkit_core::lang::{Lang, Words};
use lenovo_toolkit_core::settings::{self, PowerSyncMode};
use tray::Toast;

/// WMI trả 0x80041003 (WBEM_E_ACCESS_DENIED) khi thiếu quyền admin.
pub fn explain(e: impl std::fmt::Display) -> String {
    explain_in(e, settings::lang())
}

fn explain_in(e: impl std::fmt::Display, lang: Lang) -> String {
    let s = e.to_string();
    if s.contains("0x80041003") {
        lang.pick([
            "WMI từ chối truy cập: cần chạy bằng quyền admin",
            "WMI access denied: administrator rights are required",
            "WMI 拒绝访问：需要以管理员身份运行",
            "WMI 액세스 거부: 관리자 권한으로 실행해야 합니다",
            "WMI へのアクセスが拒否されました: 管理者として実行してください",
            "WMI ปฏิเสธการเข้าถึง: ต้องเรียกใช้ด้วยสิทธิ์ผู้ดูแล",
        ])
        .into()
    } else {
        s
    }
}

/// Tìm giá trị theo nhãn đang hiện, ở bất kỳ ngôn ngữ nào (nhãn cũ vẫn còn trên màn hình lúc vừa đổi tiếng).
fn parse_label<T: Copy>(values: impl IntoIterator<Item = T>, label: fn(T, Lang) -> &'static str, s: &str) -> Option<T> {
    values.into_iter().find(|v| Lang::ALL.into_iter().any(|l| label(*v, l) == s))
}

/// Giá trị thiếu hiển thị là "-" như bản gốc.
pub const DASH: &str = "-";

pub const APP_NAME: &str = "Lenovo Toolkit";
/// Lấy từ `Cargo.toml` (một nguồn duy nhất, cũng được nhúng vào thông tin phiên bản của file .exe).
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Tên hiển thị kèm phiên bản, ví dụ "Lenovo Toolkit v1.0.6" (tiêu đề cửa sổ, khay hệ thống).
pub fn app_title() -> String {
    format!("{APP_NAME} v{APP_VERSION}")
}

fn on_off(on: bool, lang: Lang) -> &'static str {
    if on { lang.pick(["Bật", "On", "开", "켜짐", "オン", "เปิด"]) } else { lang.pick(["Tắt", "Off", "关", "꺼짐", "オフ", "ปิด"]) }
}

fn state_toast(flag: &'static str, icon: IconKind, name: &str, on: bool, lang: Lang) -> Toast {
    Toast { flag, icon, text: format!("{name}: {}", on_off(on, lang)), on }
}

/// Thông báo cho phím chỉ báo trạng thái qua WMI (Fn Lock, camera, đèn bàn phím). `None` với phím có việc riêng.
pub fn key_toast(key: SpecialKey, lang: Lang) -> Option<Toast> {
    use SpecialKey::*;
    Some(match key {
        FnLockOn | FnLockOff => state_toast(settings::NOTIFY_FNLOCK, IconKind::Keyboard, "Fn Lock", key == FnLockOn, lang),
        CameraOn | CameraOff => state_toast(settings::NOTIFY_FNLOCK, IconKind::Camera, "Camera", key == CameraOn, lang),
        WhiteBacklightOff => backlight_toast(0, lang.pick(["Tắt", "Off", "关", "꺼짐", "オフ", "ปิด"]), lang),
        WhiteBacklightLow => backlight_toast(1, lang.pick(["Thấp", "Low", "低", "낮음", "低", "ต่ำ"]), lang),
        WhiteBacklightHigh => backlight_toast(2, lang.pick(["Cao", "High", "高", "높음", "高", "สูง"]), lang),
        FnF9 | FnR => return None,
    })
}

/// Touchpad bật khi `GetTPStatus` = 0 (khóa tắt), giống `NotifyTouchpadLockAsync` của bản gốc.
pub fn touchpad_on(tp_status: i32) -> bool {
    tp_status == 0
}

pub fn touchpad_toast(on: bool, lang: Lang) -> Toast {
    state_toast(settings::NOTIFY_TOUCHPAD, IconKind::Touchpad, "Touchpad", on, lang)
}

/// `level` 0 là tắt; `label` là nhãn mức đèn (Tắt/Thấp/Cao).
pub fn backlight_toast(level: u32, label: &str, lang: Lang) -> Toast {
    Toast {
        flag: settings::NOTIFY_BACKLIGHT,
        icon: IconKind::Backlight,
        text: format!("{}: {label}", lang.pick([
            "Đèn bàn phím",
            "Keyboard backlight",
            "键盘背光",
            "키보드 백라이트",
            "キーボードバックライト",
            "ไฟคีย์บอร์ด",
        ])),
        on: level > 0,
    }
}

pub fn mic_toast(on: bool, lang: Lang) -> Toast {
    Toast {
        flag: settings::NOTIFY_MIC,
        icon: IconKind::Mic,
        text: format!("{}: {}", lang.pick(["Micro", "Microphone", "麦克风", "마이크", "マイク", "ไมโครโฟน"]), on_off(on, lang)),
        on,
    }
}

pub fn power_toast(m: PowerMode, lang: Lang) -> Toast {
    Toast {
        flag: settings::NOTIFY_POWER,
        icon: IconKind::Power,
        text: format!("{}: {}", lang.pick(["Chế độ nguồn", "Power mode", "电源模式", "전원 모드", "電源モード", "โหมดพลังงาน"]), power_label_tr(m, lang)),
        on: true,
    }
}

#[cfg(test)]
mod app_info_tests {
    use super::*;

    #[test]
    fn toasts_cover_state_keys_and_skip_action_keys() {
        let t = key_toast(SpecialKey::FnLockOn, Lang::En).unwrap();
        assert_eq!((t.text.as_str(), t.on), ("Fn Lock: On", true));
        let t = key_toast(SpecialKey::CameraOff, Lang::Vi).unwrap();
        assert_eq!((t.text.as_str(), t.on), ("Camera: Tắt", false));
        let t = key_toast(SpecialKey::WhiteBacklightHigh, Lang::Vi).unwrap();
        assert_eq!((t.text.as_str(), t.on), ("Đèn bàn phím: Cao", true));
        assert!(!key_toast(SpecialKey::WhiteBacklightOff, Lang::En).unwrap().on);
        // Mỗi loại thông báo có cờ riêng để bật/tắt trong Settings.
        assert_eq!(key_toast(SpecialKey::CameraOn, Lang::En).unwrap().flag, settings::NOTIFY_FNLOCK);
        assert_eq!(key_toast(SpecialKey::WhiteBacklightLow, Lang::En).unwrap().flag, settings::NOTIFY_BACKLIGHT);
        assert_eq!(touchpad_toast(true, Lang::En).flag, settings::NOTIFY_TOUCHPAD);
        assert_eq!(mic_toast(true, Lang::En).flag, settings::NOTIFY_MIC);
        assert_eq!(power_toast(PowerMode::Quiet, Lang::En).flag, settings::NOTIFY_POWER);
        assert!(key_toast(SpecialKey::FnR, Lang::En).is_none());
        // GetTPStatus: 0 = khóa tắt = touchpad đang dùng; 1 = đã khóa.
        assert!(touchpad_on(0) && !touchpad_on(1));
        assert_eq!(touchpad_toast(false, Lang::En).text, "Touchpad: Off");
        assert_eq!(mic_toast(false, Lang::Vi).text, "Micro: Tắt");
        assert!(mic_toast(true, Lang::En).on && !mic_toast(false, Lang::En).on); // tắt thì icon gạch chéo
        assert_eq!(power_toast(PowerMode::Balance, Lang::En).text, "Power mode: Balance");
    }

    #[test]
    fn its_and_win_power_labels_round_trip() {
        for m in [ItsMode::Auto, ItsMode::Cool, ItsMode::Performance, ItsMode::Geek] {
            for l in Lang::ALL {
                assert_eq!(parse_its_label(its_label_tr(m, l)), Some(m), "{l:?}");
            }
        }
        for m in WinPowerMode::ALL {
            for l in Lang::ALL {
                assert_eq!(parse_win_power_label(win_power_label_tr(m, l)), Some(m), "{l:?}");
            }
        }
    }

    #[test]
    fn title_has_name_and_version() {
        assert_eq!(APP_VERSION, "1.0.7");
        assert_eq!(app_title(), "Lenovo Toolkit v1.0.7");
    }
}

pub fn temp(v: i32) -> String {
    if v < 0 { DASH.into() } else { format!("{v}°C") }
}

pub fn rpm(v: i32) -> String {
    if v < 0 { DASH.into() } else { format!("{v} RPM") }
}

pub fn percent(v: Option<u32>) -> String {
    v.map_or_else(|| DASH.into(), |p| format!("{p}%"))
}

pub fn power_label(m: PowerMode) -> &'static str {
    power_label_tr(m, Lang::En)
}

pub fn power_label_tr(m: PowerMode, lang: Lang) -> &'static str {
    match m {
        PowerMode::Quiet => lang.pick(["Yên tĩnh (Quiet)", "Quiet", "安静", "저소음", "静音", "เงียบ"]),
        PowerMode::Balance => lang.pick(["Cân bằng (Balance)", "Balance", "均衡", "균형", "バランス", "สมดุล"]),
        PowerMode::Performance => lang.pick([
            "Hiệu năng (Performance)",
            "Performance",
            "性能",
            "성능",
            "パフォーマンス",
            "ประสิทธิภาพ",
        ]),
        PowerMode::Extreme => lang.pick(["Cực đại (Extreme)", "Extreme", "极致", "익스트림", "エクストリーム", "เอ็กซ์ตรีม"]),
        PowerMode::GodMode => lang.pick(["Tùy chỉnh (Custom)", "Custom", "自定义", "사용자 지정", "カスタム", "กำหนดเอง"]),
    }
}

pub fn parse_power_label(s: &str) -> Option<PowerMode> {
    parse_label([PowerMode::Quiet, PowerMode::Balance, PowerMode::Performance, PowerMode::Extreme, PowerMode::GodMode], power_label_tr, s)
}

pub fn its_label_tr(m: ItsMode, lang: Lang) -> &'static str {
    match m {
        ItsMode::Auto => lang.pick([
            "Làm mát thông minh (Auto)",
            "Intelligent Cooling",
            "智能散热",
            "지능형 냉각",
            "インテリジェント冷却",
            "ระบายความร้อนอัจฉริยะ",
        ]),
        ItsMode::Cool => lang.pick([
            "Tiết kiệm pin (Cool)",
            "Battery Saving",
            "省电",
            "배터리 절약",
            "バッテリー節約",
            "ประหยัดแบตเตอรี่",
        ]),
        ItsMode::Performance => lang.pick([
            "Hiệu năng cao (Performance)",
            "Extreme Performance",
            "极致性能",
            "최고 성능",
            "最高パフォーマンス",
            "ประสิทธิภาพสูงสุด",
        ]),
        ItsMode::Geek => lang.pick([
            "Chế độ Geek (Quạt tối đa)",
            "Geek Mode (Full Speed)",
            "极客模式（全速）",
            "긱 모드(최대 속도)",
            "ギークモード (全速)",
            "โหมด Geek (เต็มกำลัง)",
        ]),
    }
}

pub fn parse_its_label(s: &str) -> Option<ItsMode> {
    parse_label([ItsMode::Auto, ItsMode::Cool, ItsMode::Performance, ItsMode::Geek], its_label_tr, s)
}

pub fn win_power_label_tr(m: WinPowerMode, lang: Lang) -> &'static str {
    match m {
        WinPowerMode::BestPowerEfficiency => lang.pick([
            "Tiết kiệm năng lượng",
            "Best Power Efficiency",
            "最佳能效",
            "최고의 전원 효율성",
            "最適な電力効率",
            "ประหยัดพลังงานสูงสุด",
        ]),
        WinPowerMode::Balanced => lang.pick(["Cân bằng", "Balanced", "平衡", "균형 조정", "バランス", "สมดุล"]),
        WinPowerMode::BestPerformance => lang.pick([
            "Hiệu năng tối đa",
            "Best Performance",
            "最佳性能",
            "최고 성능",
            "最適なパフォーマンス",
            "ประสิทธิภาพสูงสุด",
        ]),
    }
}

pub fn win_power_options(lang: Lang) -> Vec<String> {
    WinPowerMode::ALL
        .into_iter()
        .map(|m| win_power_label_tr(m, lang).to_string())
        .collect()
}

pub fn parse_win_power_label(s: &str) -> Option<WinPowerMode> {
    parse_label(WinPowerMode::ALL, win_power_label_tr, s)
}

pub const BATTERY_LABELS: [(BatteryState, &str); 3] = [
    (BatteryState::Conservation, "Conservation"),
    (BatteryState::Normal, "Normal"),
    (BatteryState::RapidCharge, "Rapid Charge"),
];

pub fn battery_label(s: BatteryState) -> &'static str {
    battery_label_tr(s, Lang::En)
}

pub fn battery_label_tr(s: BatteryState, lang: Lang) -> &'static str {
    match s {
        BatteryState::Conservation => lang.pick([
            "Bảo vệ pin (80%)",
            "Conservation",
            "养护模式 (80%)",
            "배터리 보호(80%)",
            "バッテリー保護 (80%)",
            "ถนอมแบตเตอรี่ (80%)",
        ]),
        BatteryState::Normal => lang.pick([
            "Sạc thường (100%)",
            "Normal",
            "常规 (100%)",
            "일반 충전(100%)",
            "通常充電 (100%)",
            "ชาร์จปกติ (100%)",
        ]),
        BatteryState::RapidCharge => lang.pick(["Sạc nhanh", "Rapid Charge", "快速充电", "고속 충전", "急速充電", "ชาร์จเร็ว"]),
    }
}

pub fn battery_options(lang: Lang) -> Vec<String> {
    [BatteryState::Conservation, BatteryState::Normal, BatteryState::RapidCharge]
        .into_iter()
        .map(|b| battery_label_tr(b, lang).to_string())
        .collect()
}

pub fn parse_battery_label(s: &str) -> Option<BatteryState> {
    parse_label([BatteryState::Conservation, BatteryState::Normal, BatteryState::RapidCharge], battery_label_tr, s)
}

pub const USB_LABELS: [(AlwaysOnUsb, &str); 3] = [
    (AlwaysOnUsb::Off, "Off"),
    (AlwaysOnUsb::OnWhenSleeping, "On, when sleeping"),
    (AlwaysOnUsb::OnAlways, "On, always"),
];

pub fn usb_label(s: AlwaysOnUsb) -> &'static str {
    usb_label_tr(s, Lang::En)
}

pub fn usb_label_tr(s: AlwaysOnUsb, lang: Lang) -> &'static str {
    match s {
        AlwaysOnUsb::Off => lang.pick(["Tắt", "Off", "关", "꺼짐", "オフ", "ปิด"]),
        AlwaysOnUsb::OnWhenSleeping => lang.pick([
            "Bật khi máy ngủ",
            "On, when sleeping",
            "睡眠时供电",
            "절전 중에 켜짐",
            "スリープ中はオン",
            "เปิดขณะสลีป",
        ]),
        AlwaysOnUsb::OnAlways => lang.pick(["Luôn bật", "On, always", "始终供电", "항상 켜짐", "常にオン", "เปิดตลอด"]),
    }
}

pub fn usb_options(lang: Lang) -> Vec<String> {
    [AlwaysOnUsb::Off, AlwaysOnUsb::OnWhenSleeping, AlwaysOnUsb::OnAlways]
        .into_iter()
        .map(|u| usb_label_tr(u, lang).to_string())
        .collect()
}

pub fn parse_usb_label(s: &str) -> Option<AlwaysOnUsb> {
    parse_label([AlwaysOnUsb::Off, AlwaysOnUsb::OnWhenSleeping, AlwaysOnUsb::OnAlways], usb_label_tr, s)
}

/// Nhãn mức đèn bàn phím: 0 Off, 1 Low, 2 High, 3 Auto.
const KBD_LABELS: [Words; 4] = [
    ["Tắt", "Off", "关", "꺼짐", "オフ", "ปิด"],
    ["Thấp", "Low", "低", "낮음", "低", "ต่ำ"],
    ["Cao", "High", "高", "높음", "高", "สูง"],
    ["Tự động", "Auto", "自动", "자동", "自動", "อัตโนมัติ"],
];

pub fn kbd_label_tr(level: u32, lang: Lang) -> &'static str {
    KBD_LABELS.get(level as usize).map_or(DASH, |w| lang.pick(*w))
}

pub fn kbd_options(max_level: u32) -> Vec<String> {
    kbd_options_tr(max_level, Lang::En)
}

pub fn kbd_options_tr(max_level: u32, lang: Lang) -> Vec<String> {
    KBD_LABELS.iter().take(max_level as usize + 1).map(|w| lang.pick(*w).to_string()).collect()
}

pub fn parse_kbd_label(s: &str) -> Option<u32> {
    parse_label(0..KBD_LABELS.len() as u32, kbd_label_tr, s)
}

pub fn hybrid_label_tr(m: HybridMode, lang: Lang) -> &'static str {
    match m {
        HybridMode::On => lang.pick(["Hybrid (Tự động chuyển)", "Hybrid", "混合模式", "하이브리드", "ハイブリッド", "ไฮบริด"]),
        HybridMode::OnIGPUOnly => lang.pick([
            "Chỉ iGPU (Tiết kiệm pin)",
            "Hybrid-iGPU Only",
            "混合模式（仅核显）",
            "하이브리드(iGPU 전용)",
            "ハイブリッド (iGPU のみ)",
            "ไฮบริด (iGPU เท่านั้น)",
        ]),
        HybridMode::OnAuto => lang.pick([
            "Hybrid-Tự động ngắt dGPU",
            "Hybrid-Auto",
            "混合模式（自动）",
            "하이브리드(자동)",
            "ハイブリッド (自動)",
            "ไฮบริด (อัตโนมัติ)",
        ]),
        HybridMode::Off => lang.pick([
            "Chỉ card rời (dGPU)",
            "dGPU",
            "独显直连 (dGPU)",
            "외장 GPU(dGPU)",
            "専用 GPU (dGPU)",
            "การ์ดจอแยก (dGPU)",
        ]),
    }
}

pub fn parse_hybrid_label(s: &str) -> Option<HybridMode> {
    parse_label([HybridMode::On, HybridMode::OnIGPUOnly, HybridMode::OnAuto, HybridMode::Off], hybrid_label_tr, s)
}

pub fn autorun_label_tr(s: AutorunState, lang: Lang) -> &'static str {
    match s {
        AutorunState::Disabled => lang.pick(["Tắt", "Disabled", "禁用", "사용 안 함", "無効", "ปิดใช้งาน"]),
        AutorunState::Enabled => lang.pick(["Bật", "Enabled", "启用", "사용", "有効", "เปิดใช้งาน"]),
        AutorunState::EnabledDelayed => lang.pick([
            "Bật (trễ 30 giây)",
            "Enabled (delayed)",
            "启用（延迟 30 秒）",
            "사용(30초 지연)",
            "有効 (30 秒遅延)",
            "เปิดใช้งาน (หน่วง 30 วินาที)",
        ]),
    }
}

pub fn autorun_options(lang: Lang) -> Vec<String> {
    [AutorunState::Disabled, AutorunState::Enabled, AutorunState::EnabledDelayed]
        .into_iter()
        .map(|a| autorun_label_tr(a, lang).to_string())
        .collect()
}

pub fn parse_autorun_label(s: &str) -> Option<AutorunState> {
    parse_label([AutorunState::Disabled, AutorunState::Enabled, AutorunState::EnabledDelayed], autorun_label_tr, s)
}

pub fn powersync_label_tr(m: PowerSyncMode, lang: Lang) -> &'static str {
    match m {
        PowerSyncMode::WindowsPowerMode => lang.pick([
            "Chế độ nguồn Windows",
            "Windows Power Mode",
            "Windows 电源模式",
            "Windows 전원 모드",
            "Windows の電源モード",
            "โหมดพลังงานของ Windows",
        ]),
        PowerSyncMode::WindowsPowerPlan => lang.pick([
            "Gói nguồn (Power Plan)",
            "Windows Power Plan",
            "Windows 电源计划",
            "Windows 전원 관리 옵션",
            "Windows の電源プラン",
            "แผนพลังงานของ Windows",
        ]),
        PowerSyncMode::Disabled => lang.pick(["Tắt", "Disabled", "禁用", "사용 안 함", "無効", "ปิดใช้งาน"]),
    }
}

pub fn powersync_options(lang: Lang) -> Vec<String> {
    [PowerSyncMode::WindowsPowerMode, PowerSyncMode::WindowsPowerPlan, PowerSyncMode::Disabled]
        .into_iter()
        .map(|m| powersync_label_tr(m, lang).to_string())
        .collect()
}

pub fn parse_powersync_label(s: &str) -> Option<PowerSyncMode> {
    parse_label([PowerSyncMode::WindowsPowerMode, PowerSyncMode::WindowsPowerPlan, PowerSyncMode::Disabled], powersync_label_tr, s)
}

pub fn custom_cap_tr(id: u32, lang: Lang) -> Option<(&'static str, &'static str, &'static str)> {
    let info = lenovo_toolkit_core::custom::cap_info(id)?;
    // Tiếng Anh lấy từ `cap_info`; ở đây là Việt, Trung, Hàn, Nhật, Thái.
    const NONE: [&str; 5] = [""; 5];
    let (title, description, warning) = match id {
        0x0102_FF00 => (
            [
                "Giới hạn công suất dài hạn CPU (PL1)",
                "CPU 长时功率限制 (PL1)",
                "CPU 장기 전력 제한(PL1)",
                "CPU 長時間電力制限 (PL1)",
                "ขีดจำกัดกำลังไฟ CPU ระยะยาว (PL1)",
            ],
            [
                "Công suất tối đa CPU được phép duy trì liên tục khi tải nặng kéo dài.",
                "CPU 在长时间高负载下可持续使用的最大功率。",
                "장시간 부하에서 CPU가 계속 사용할 수 있는 최대 전력입니다.",
                "長時間の負荷で CPU が継続して使用できる最大電力です。",
                "กำลังไฟสูงสุดที่ CPU ใช้ได้ต่อเนื่องเมื่อโหลดหนักเป็นเวลานาน",
            ],
            NONE,
        ),
        0x0101_FF00 => (
            [
                "Giới hạn công suất ngắn hạn CPU (PL2)",
                "CPU 短时功率限制 (PL2)",
                "CPU 단기 전력 제한(PL2)",
                "CPU 短時間電力制限 (PL2)",
                "ขีดจำกัดกำลังไฟ CPU ระยะสั้น (PL2)",
            ],
            [
                "Công suất tối đa CPU được phép rút trong các đợt tăng tốc ngắn.",
                "CPU 在短时爆发高负载时可使用的最大功率。",
                "순간적으로 부하가 높을 때 CPU가 잠시 사용할 수 있는 최대 전력입니다.",
                "短時間の高負荷時に CPU が使用できる最大電力です。",
                "กำลังไฟสูงสุดที่ CPU ใช้ได้ในช่วงเร่งความเร็วสั้น ๆ",
            ],
            NONE,
        ),
        0x0103_FF00 => (
            [
                "Giới hạn công suất đỉnh CPU (Peak)",
                "CPU 峰值功率限制",
                "CPU 최대 순간 전력 제한",
                "CPU ピーク電力制限",
                "ขีดจำกัดกำลังไฟสูงสุดชั่วขณะของ CPU",
            ],
            [
                "Ngưỡng công suất tức thời tối đa để bảo vệ mạch cấp nguồn.",
                "瞬时功率峰值的绝对上限，用于保护供电电路。",
                "전압 조정기를 보호하기 위한 순간 전력의 절대 한도입니다.",
                "電圧レギュレーターを保護するための、瞬間的な電力の上限です。",
                "ขีดจำกัดสูงสุดของกำลังไฟชั่วขณะเพื่อป้องกันวงจรจ่ายไฟ",
            ],
            [
                "Đặt quá cao có thể gây sập nguồn đột ngột hoặc mất ổn định khi tải nặng tức thời.",
                "设置过高可能导致电脑在瞬时高负载下突然关机或不稳定。",
                "너무 높게 설정하면 순간적인 고부하에서 갑자기 꺼지거나 불안정해질 수 있습니다.",
                "高くしすぎると、瞬間的な高負荷時に突然電源が落ちたり不安定になったりすることがあります。",
                "หากตั้งสูงเกินไป เครื่องอาจดับกะทันหันหรือไม่เสถียรเมื่อโหลดหนักฉับพลัน",
            ],
        ),
        0x0106_FF00 => (
            [
                "Giới hạn công suất CPU khi tải chéo (Cross Loading)",
                "CPU 长时功率限制（双负载）",
                "CPU 장기 전력 제한(교차 부하)",
                "CPU 長時間電力制限 (クロスロード)",
                "ขีดจำกัดกำลังไฟ CPU ระยะยาว (Cross Loading)",
            ],
            [
                "Giới hạn công suất duy trì của CPU khi GPU cũng đang chạy tải nặng.",
                "显卡同时处于高负载时，CPU 的持续功率限制。",
                "GPU도 부하가 높을 때 CPU에 적용되는 지속 전력 제한입니다.",
                "GPU も高負荷のときに CPU に適用される継続電力の制限です。",
                "ขีดจำกัดกำลังไฟต่อเนื่องของ CPU เมื่อ GPU โหลดหนักพร้อมกัน",
            ],
            NONE,
        ),
        0x0107_FF00 => (
            [
                "Thời gian duy trì PL2 (PL2 Tau)",
                "PL2 持续时间 (Tau)",
                "PL2 유지 시간(Tau)",
                "PL2 持続時間 (Tau)",
                "ระยะเวลาคง PL2 (Tau)",
            ],
            [
                "Thời gian tối đa CPU được phép giữ ở mức công suất ngắn hạn PL2.",
                "CPU 可保持短时功率限制的时长。",
                "CPU가 단기 전력 제한을 유지할 수 있는 시간입니다.",
                "CPU が短時間電力制限を維持できる時間です。",
                "ระยะเวลาที่ CPU คงกำลังไฟระยะสั้นไว้ได้",
            ],
            NONE,
        ),
        0x0105_FF00 => (
            [
                "Giới hạn công suất APU sPPT",
                "APU sPPT 功率限制",
                "APU sPPT 전력 제한",
                "APU sPPT 電力制限",
                "ขีดจำกัดกำลังไฟ APU sPPT",
            ],
            [
                "Ngưỡng công suất phản hồi chậm dành cho APU AMD.",
                "AMD APU 的慢速封装功率 (sPPT) 限制。",
                "AMD APU 패키지의 저속 응답 전력(sPPT) 제한입니다.",
                "AMD APU の低速応答パッケージ電力 (sPPT) の制限です。",
                "ขีดจำกัดกำลังไฟแบบตอบสนองช้า (sPPT) ของ AMD APU",
            ],
            NONE,
        ),
        0x0104_FF00 => (
            [
                "Giới hạn nhiệt độ CPU",
                "CPU 温度限制",
                "CPU 온도 제한",
                "CPU 温度制限",
                "ขีดจำกัดอุณหภูมิ CPU",
            ],
            [
                "Ngưỡng nhiệt độ mục tiêu mà tại đó CPU bắt đầu giảm xung để hạ nhiệt.",
                "CPU 达到此温度后开始降频。",
                "CPU가 성능을 낮추기 시작하는 목표 온도입니다.",
                "CPU がサーマルスロットリングを始める目標温度です。",
                "อุณหภูมิที่ CPU เริ่มลดความเร็วเพื่อลดความร้อน",
            ],
            [
                "Ngưỡng nhiệt cao hơn sẽ làm tăng nhiệt lượng và tiếng ồn quạt.",
                "温度限制越高，发热和风扇噪音越大。",
                "온도 한도를 높이면 발열과 팬 소음이 커집니다.",
                "温度の上限を上げると、熱の負担とファンの騒音が増えます。",
                "ยิ่งตั้งอุณหภูมิสูง ความร้อนและเสียงพัดลมยิ่งเพิ่มขึ้น",
            ],
        ),
        0x0201_FF00 => (
            [
                "Tăng cường công suất GPU (Dynamic Boost)",
                "GPU 动态加速功率 (Dynamic Boost)",
                "GPU 전력 부스트(Dynamic Boost)",
                "GPU 電力ブースト (Dynamic Boost)",
                "เพิ่มกำลังไฟ GPU (Dynamic Boost)",
            ],
            [
                "Công suất bổ sung mà GPU được phép dùng thêm trên mức cơ bản.",
                "GPU 在基础功率之上可额外使用的功率。",
                "GPU가 기본 전력 제한에 더해 쓸 수 있는 전력입니다.",
                "GPU が基本の制限に加えて使用できる電力です。",
                "กำลังไฟที่ GPU ใช้เพิ่มได้จากขีดจำกัดพื้นฐาน",
            ],
            NONE,
        ),
        0x0202_FF00 => (
            [
                "Công suất GPU cơ bản (Configurable TGP)",
                "GPU 基础功率 (Configurable TGP)",
                "GPU 기본 전력(Configurable TGP)",
                "GPU 基本電力 (Configurable TGP)",
                "กำลังไฟพื้นฐานของ GPU (Configurable TGP)",
            ],
            [
                "Mức công suất nền tảng cấp cho GPU (chưa tính phần Dynamic Boost).",
                "分配给 GPU 的基础持续功率，不含动态加速部分。",
                "동적 부스트를 제외하고 GPU에 할당되는 기본 지속 전력입니다.",
                "ダイナミックブーストを除いた、GPU に割り当てる基本の継続電力です。",
                "กำลังไฟต่อเนื่องพื้นฐานของ GPU ไม่รวม Dynamic Boost",
            ],
            NONE,
        ),
        0x0203_FF00 => (
            [
                "Giới hạn nhiệt độ GPU",
                "GPU 温度限制",
                "GPU 온도 제한",
                "GPU 温度制限",
                "ขีดจำกัดอุณหภูมิ GPU",
            ],
            [
                "Ngưỡng nhiệt độ mục tiêu mà tại đó GPU bắt đầu giảm xung để hạ nhiệt.",
                "GPU 达到此温度后开始降频。",
                "GPU가 성능을 낮추기 시작하는 목표 온도입니다.",
                "GPU がサーマルスロットリングを始める目標温度です。",
                "อุณหภูมิที่ GPU เริ่มลดความเร็วเพื่อลดความร้อน",
            ],
            [
                "Ngưỡng nhiệt cao hơn sẽ làm tăng tải nhiệt lên nhân đồ họa.",
                "温度限制越高，显卡核心的热负荷越大。",
                "온도 한도를 높이면 그래픽 프로세서의 열 부담이 커집니다.",
                "温度の上限を上げると、グラフィックスプロセッサの熱の負担が増えます。",
                "ยิ่งตั้งอุณหภูมิสูง ชิปกราฟิกยิ่งรับความร้อนมากขึ้น",
            ],
        ),
        0x0204_FF00 => (
            [
                "Tổng công suất mục tiêu khi cắm sạc (AC)",
                "接通电源时的总功率目标",
                "전원 연결 시 총 처리 전력 목표",
                "電源接続時の合計処理電力の目標",
                "เป้าหมายกำลังไฟรวมเมื่อเสียบปลั๊ก (AC)",
            ],
            [
                "Ngưỡng công suất CPU kích hoạt điều chỉnh điện năng động cho GPU khi cắm sạc.",
                "接通电源时，触发 GPU 动态功率调整的 CPU 功率阈值。",
                "전원 연결 상태에서 GPU의 동적 전력 조정을 시작하는 CPU 전력 기준입니다.",
                "電源接続時に GPU の動的な電力調整を始める CPU 電力のしきい値です。",
                "ระดับกำลังไฟของ CPU ที่เริ่มปรับกำลังไฟ GPU แบบไดนามิกเมื่อเสียบปลั๊ก",
            ],
            NONE,
        ),
        0x020B_FF00 => (
            [
                "Công suất mượn từ GPU sang CPU",
                "GPU 向 CPU 动态加速",
                "GPU → CPU 동적 부스트",
                "GPU から CPU へのダイナミックブースト",
                "กำลังไฟที่ GPU แบ่งให้ CPU",
            ],
            [
                "Công suất tối đa mà CPU được phép mượn động từ ngân sách điện của GPU.",
                "CPU 可从 GPU 功率预算中动态借用的最大额外功率。",
                "CPU가 GPU 전력 예산에서 동적으로 빌려 쓸 수 있는 최대 추가 전력입니다.",
                "CPU が GPU の電力枠から動的に借りられる追加電力の最大値です。",
                "กำลังไฟเพิ่มเติมสูงสุดที่ CPU ยืมจากโควตาของ GPU ได้",
            ],
            NONE,
        ),
        _ => return Some((info.title, info.description, info.warning)),
    };
    let pick = |en, [vi, zh, ko, ja, th]: [&'static str; 5]| lang.pick([vi, en, zh, ko, ja, th]);
    Some((pick(info.title, title), pick(info.description, description), pick(info.warning, warning)))
}

pub fn ram_text(used_gb: f64, total_gb: f64) -> String {
    format!("{used_gb:.1}/{total_gb:.1} GB")
}

pub fn watt_signed(mw: Option<i32>) -> String {
    match mw {
        None => DASH.into(),
        Some(0) => "0.00 W".into(),
        Some(v) => format!("{:+.2} W", f64::from(v) / 1000.0),
    }
}

pub fn wh_text(mwh: u32) -> String {
    if mwh == 0 {
        DASH.into()
    } else {
        format!("{:.2} Wh", f64::from(mwh) / 1000.0)
    }
}

pub fn temp_f64(c: Option<f64>) -> String {
    c.map_or_else(|| DASH.into(), |v| format!("{v:.1} °C"))
}

pub fn battery_status_line(d: &BatteryDetail, lang: Lang) -> String {
    if d.ac_online {
        if d.is_charging || d.rate_mw.is_some_and(|r| r > 0) {
            lang.pick([
                "Đã cắm sạc, đang sạc...",
                "Connected, charging...",
                "已接通电源，正在充电...",
                "전원 연결됨, 충전 중...",
                "電源接続、充電中...",
                "เสียบปลั๊กแล้ว กำลังชาร์จ...",
            ]).into()
        } else {
            lang.pick([
                "Đã cắm sạc, không sạc",
                "Connected, not charging",
                "已接通电源，未充电",
                "전원 연결됨, 충전 안 함",
                "電源接続、充電していません",
                "เสียบปลั๊กแล้ว ไม่ได้ชาร์จ",
            ]).into()
        }
    } else if let Some(secs) = d.life_remaining_secs {
        let hours = secs / 3600;
        let mins = (secs % 3600) / 60;
        if hours > 0 {
            lang.pick([
                "Thời lượng ước tính còn lại: {h} giờ {m} phút",
                "Estimated time remaining: {h}h {m}m",
                "预计剩余时间：{h} 小时 {m} 分钟",
                "예상 남은 시간: {h}시간 {m}분",
                "推定残り時間: {h} 時間 {m} 分",
                "เวลาที่เหลือโดยประมาณ: {h} ชม. {m} นาที",
            ])
        } else {
            lang.pick([
                "Thời lượng ước tính còn lại: {m} phút",
                "Estimated time remaining: {m}m",
                "预计剩余时间：{m} 分钟",
                "예상 남은 시간: {m}분",
                "推定残り時間: {m} 分",
                "เวลาที่เหลือโดยประมาณ: {m} นาที",
            ])
        }
        .replace("{h}", &hours.to_string())
        .replace("{m}", &mins.to_string())
    } else {
        lang.pick([
            "Đang xả pin (đang ước tính...)",
            "Discharging (estimating time...)",
            "正在放电（正在估算时间...）",
            "방전 중(시간 계산 중...)",
            "放電中 (残り時間を計算中...)",
            "กำลังใช้แบตเตอรี่ (กำลังประเมินเวลา...)",
        ]).into()
    }
}

/// Tách giá trị hiển thị thành (số, đơn vị) để ô Pin vẽ số lớn và đơn vị nhỏ: "31.8 °C" thành ("31.8", "°C").
pub fn split_unit(v: &str) -> (&str, &str) {
    v.split_once(' ').unwrap_or((v, ""))
}

/// Dòng tóm tắt dưới biểu đồ mức pin: "Đã dùng 12%, trung bình 14.2 W".
pub fn chart_summary(used: i32, avg_w: Option<f32>, lang: Lang) -> String {
    let head = match used.signum() {
        1 => lang.pick(["Đã dùng {n}%", "Used {n}%", "已使用 {n}%", "{n}% 사용", "{n}% 使用", "ใช้ไป {n}%"]),
        -1 => lang.pick(["Đã sạc {n}%", "Charged {n}%", "已充电 {n}%", "{n}% 충전", "{n}% 充電", "ชาร์จแล้ว {n}%"]),
        _ => lang.pick(["Mức pin không đổi", "No change", "电量无变化", "변화 없음", "変化なし", "ไม่เปลี่ยนแปลง"]),
    }
    .replace("{n}", &used.abs().to_string());
    match avg_w {
        Some(w) => lang
            .pick([
                "{head}, trung bình {w} W",
                "{head}, average {w} W",
                "{head}，平均 {w} W",
                "{head}, 평균 {w} W",
                "{head}、平均 {w} W",
                "{head} เฉลี่ย {w} W",
            ])
            .replace("{head}", &head)
            .replace("{w}", &format!("{w:.1}")),
        None => head,
    }
}

/// Tạo danh sách hàng thông tin trang Battery theo đúng thứ tự và nhãn của `BatteryPage.xaml` gốc.
pub fn build_battery_rows(d: &BatteryDetail, lang: Lang) -> Vec<(&'static str, &'static str, String)> {
    let mut rows = Vec::with_capacity(11);
    rows.push((
        lang.pick(["Nhiệt độ pin", "Battery temperature", "电池温度", "배터리 온도", "バッテリー温度", "อุณหภูมิแบตเตอรี่"]),
        lang.pick([
            "Nhiệt độ hiện tại của viên pin.",
            "Current temperature of the battery.",
            "电池当前温度。",
            "현재 배터리 온도입니다.",
            "現在のバッテリー温度です。",
            "อุณหภูมิแบตเตอรี่ในขณะนี้",
        ]),
        temp_f64(d.temperature_c),
    ));
    rows.push((
        lang.pick(["Sạc / xả", "Discharge rate", "充电 / 放电", "충전 / 방전", "充電 / 放電", "ชาร์จ / คายประจุ"]),
        lang.pick([
            "Tốc độ nạp hoặc xả điện hiện tại của pin.",
            "Rate at which battery is charged (+), or discharged (-).",
            "当前充电 (+) 或放电 (-) 的功率。",
            "현재 충전(+) 또는 방전(-) 전력입니다.",
            "現在の充電 (+) または放電 (-) の電力です。",
            "กำลังไฟขณะชาร์จ (+) หรือคายประจุ (-)",
        ]),
        watt_signed(d.rate_mw),
    ));
    rows.push((
        lang.pick(["Thấp nhất", "Minimum discharge rate", "最低", "최저", "最小", "ต่ำสุด"]),
        lang.pick([
            "Trong phiên này.",
            "Minimum rate at which battery is charged (+), or discharged (-).",
            "本次运行期间。",
            "이번 실행 중 기록입니다.",
            "今回の起動以降の値です。",
            "ตั้งแต่เปิดแอปครั้งนี้",
        ]),
        watt_signed(d.min_rate_mw),
    ));
    rows.push((
        lang.pick(["Cao nhất", "Maximum discharge rate", "最高", "최고", "最大", "สูงสุด"]),
        lang.pick([
            "Trong phiên này.",
            "Maximum rate at which battery is charged (+), or discharged (-).",
            "本次运行期间。",
            "이번 실행 중 기록입니다.",
            "今回の起動以降の値です。",
            "ตั้งแต่เปิดแอปครั้งนี้",
        ]),
        watt_signed(d.max_rate_mw),
    ));
    rows.push((
        lang.pick(["Hiện tại", "Current capacity", "当前容量", "현재 용량", "現在の容量", "ความจุปัจจุบัน"]),
        lang.pick([
            "Năng lượng đang tích trữ trong pin.",
            "Current battery capacity.",
            "电池当前存储的电量。",
            "현재 배터리에 남은 용량입니다.",
            "現在バッテリーに残っている容量です。",
            "พลังงานที่เหลือในแบตเตอรี่",
        ]),
        wh_text(d.current_capacity_mwh),
    ));
    rows.push((
        lang.pick(["Khi sạc đầy", "Full charge capacity", "充满容量", "완충 용량", "満充電容量", "ความจุเมื่อชาร์จเต็ม"]),
        lang.pick([
            "Tối đa thực tế.",
            "Battery capacity when fully charged.",
            "充满电时的实际容量。",
            "완전히 충전했을 때의 용량입니다.",
            "満充電時の実際の容量です。",
            "ความจุจริงเมื่อชาร์จเต็ม",
        ]),
        wh_text(d.full_charge_capacity_mwh),
    ));
    rows.push((
        lang.pick(["Thiết kế", "Design capacity", "设计容量", "설계 용량", "設計容量", "ความจุตามการออกแบบ"]),
        lang.pick([
            "Gốc khi xuất xưởng.",
            "Battery capacity as designed.",
            "出厂设计容量。",
            "출고 시 설계된 용량입니다.",
            "出荷時の設計上の容量です。",
            "ความจุเดิมจากโรงงาน",
        ]),
        wh_text(d.design_capacity_mwh),
    ));
    rows.push((
        lang.pick(["Độ bền pin", "Battery health", "电池健康度", "배터리 상태", "バッテリーの状態", "สุขภาพแบตเตอรี่"]),
        lang.pick([
            "Dung lượng sạc đầy so với thiết kế.",
            "Battery maximum charge capacity.",
            "充满容量与设计容量之比。",
            "설계 용량 대비 완충 용량입니다.",
            "設計容量に対する満充電容量です。",
            "ความจุเมื่อชาร์จเต็มเทียบกับการออกแบบ",
        ]),
        d.health_percent()
            .map_or_else(|| DASH.into(), |h| format!("{h:.2} %")),
    ));
    rows.push((
        lang.pick(["Số chu kỳ sạc", "Cycle count", "循环次数", "충전 횟수", "充放電回数", "รอบการชาร์จ"]),
        lang.pick([
            "Tổng số lần nạp và xả của viên pin.",
            "Number of charge/discharge cycles.",
            "充放电循环总次数。",
            "총 충전 및 방전 횟수입니다.",
            "充電と放電の合計回数です。",
            "จำนวนรอบชาร์จและคายประจุทั้งหมด",
        ]),
        d.cycle_count.to_string(),
    ));
    if let Some(mfg) = &d.manufacture_date {
        rows.push((
            lang.pick(["Ngày sản xuất", "Manufacture date", "生产日期", "제조일", "製造日", "วันที่ผลิต"]),
            lang.pick([
                "Ngày viên pin ra khỏi nhà máy.",
                "When was the battery manufactured.",
                "电池的生产日期。",
                "배터리가 제조된 날짜입니다.",
                "バッテリーが製造された日です。",
                "วันที่ผลิตแบตเตอรี่",
            ]),
            mfg.clone(),
        ));
    }
    if let Some(first) = &d.first_use_date {
        rows.push((
            lang.pick(["Ngày sử dụng đầu tiên", "First use date", "首次使用日期", "최초 사용일", "初回使用日", "วันที่ใช้ครั้งแรก"]),
            lang.pick([
                "Ngày viên pin được kích hoạt.",
                "When was the battery first used.",
                "电池首次使用的日期。",
                "배터리를 처음 사용한 날짜입니다.",
                "バッテリーを初めて使用した日です。",
                "วันที่เริ่มใช้แบตเตอรี่",
            ]),
            first.clone(),
        ));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_round_trip() {
        for m in [PowerMode::Quiet, PowerMode::Balance, PowerMode::Performance, PowerMode::Extreme, PowerMode::GodMode] {
            assert_eq!(parse_power_label(power_label(m)), Some(m));
        }
        assert_eq!(power_label(PowerMode::GodMode), "Custom");
        for (b, l) in BATTERY_LABELS {
            assert_eq!(parse_battery_label(l), Some(b));
            assert_eq!(battery_label(b), l);
        }
        for (u, l) in USB_LABELS {
            assert_eq!(parse_usb_label(l), Some(u));
            assert_eq!(usb_label(u), l);
        }
        assert_eq!(parse_power_label("bogus"), None);
    }

    /// Nhãn gửi từ ô chọn phải ra đúng giá trị ở mọi ngôn ngữ, không trùng với nhãn khác.
    #[test]
    fn labels_round_trip_in_every_language() {
        for l in Lang::ALL {
            for m in [PowerMode::Quiet, PowerMode::Balance, PowerMode::Performance, PowerMode::Extreme, PowerMode::GodMode] {
                assert_eq!(parse_power_label(power_label_tr(m, l)), Some(m), "{l:?}");
            }
            for (b, _) in BATTERY_LABELS {
                assert_eq!(parse_battery_label(battery_label_tr(b, l)), Some(b), "{l:?}");
            }
            for (u, _) in USB_LABELS {
                assert_eq!(parse_usb_label(usb_label_tr(u, l)), Some(u), "{l:?}");
            }
            for level in 0..4 {
                assert_eq!(parse_kbd_label(kbd_label_tr(level, l)), Some(level), "{l:?}");
            }
            for m in [HybridMode::On, HybridMode::OnIGPUOnly, HybridMode::OnAuto, HybridMode::Off] {
                assert_eq!(parse_hybrid_label(hybrid_label_tr(m, l)), Some(m), "{l:?}");
            }
            for a in [AutorunState::Disabled, AutorunState::Enabled, AutorunState::EnabledDelayed] {
                assert_eq!(parse_autorun_label(autorun_label_tr(a, l)), Some(a), "{l:?}");
            }
            for m in [PowerSyncMode::WindowsPowerMode, PowerSyncMode::WindowsPowerPlan, PowerSyncMode::Disabled] {
                assert_eq!(parse_powersync_label(powersync_label_tr(m, l)), Some(m), "{l:?}");
            }
        }
    }

    /// Câu có chỗ trống `{...}` phải được điền hết ở mọi ngôn ngữ.
    #[test]
    fn placeholders_are_filled_in_every_language() {
        for l in Lang::ALL {
            for used in [-3, 0, 12] {
                assert!(!chart_summary(used, Some(14.2), l).contains('{'), "{l:?}");
            }
        }
    }

    #[test]
    fn keyboard_levels() {
        assert_eq!(kbd_options(0), vec!["Off"]);
        assert_eq!(kbd_options(2), vec!["Off", "Low", "High"]);
        assert_eq!(kbd_options(3).len(), 4);
        assert_eq!(parse_kbd_label("High"), Some(2));
        assert_eq!(parse_kbd_label("x"), None);
    }

    #[test]
    fn formatting() {
        assert_eq!(temp(-1), "-");
        assert_eq!(temp(49), "49°C");
        assert_eq!(rpm(1900), "1900 RPM");
        assert_eq!(rpm(-1), "-");
        assert_eq!(percent(Some(78)), "78%");
        assert_eq!(percent(None), "-");
        assert_eq!(ram_text(10.84, 15.7), "10.8/15.7 GB");
    }

    #[test]
    fn access_denied_is_explained() {
        assert!(explain_in("HRESULT Call failed with: 0x80041003", Lang::Vi).contains("quyền admin"));
        assert_eq!(explain_in("lỗi khác", Lang::Zh), "lỗi khác");
    }

    #[test]
    fn splits_unit_and_summarizes_chart() {
        assert_eq!(split_unit("31.8 °C"), ("31.8", "°C"));
        assert_eq!(split_unit("2024-03-12"), ("2024-03-12", ""));
        assert_eq!(split_unit("-"), ("-", ""));
        assert_eq!(chart_summary(12, Some(14.2), Lang::Vi), "Đã dùng 12%, trung bình 14.2 W");
        assert_eq!(chart_summary(-3, None, Lang::Vi), "Đã sạc 3%");
        assert_eq!(chart_summary(0, None, Lang::En), "No change");
    }

    #[test]
    fn formats_battery_details_and_rows() {
        use lenovo_toolkit_core::battery::BatteryDetail;
        assert_eq!(watt_signed(Some(15_230)), "+15.23 W");
        assert_eq!(watt_signed(Some(-12_500)), "-12.50 W");
        assert_eq!(watt_signed(Some(0)), "0.00 W");
        assert_eq!(watt_signed(None), "-");
        assert_eq!(wh_text(75_400), "75.40 Wh");
        assert_eq!(wh_text(0), "-");
        assert_eq!(temp_f64(Some(31.42)), "31.4 °C");
        assert_eq!(temp_f64(None), "-");

        let d = BatteryDetail {
            ac_online: true,
            is_charging: false,
            is_low_battery: false,
            percent: 80,
            life_remaining_secs: None,
            rate_mw: Some(0),
            min_rate_mw: Some(0),
            max_rate_mw: Some(0),
            current_capacity_mwh: 64_000,
            full_charge_capacity_mwh: 78_000,
            design_capacity_mwh: 80_000,
            cycle_count: 42,
            temperature_c: Some(29.5),
            manufacture_date: Some("2024-03-12".into()),
            first_use_date: Some("2024-06-01".into()),
        };
        assert_eq!(battery_status_line(&d, Lang::En), "Connected, not charging");
        assert_eq!(battery_status_line(&d, Lang::Vi), "Đã cắm sạc, không sạc");
        let rows = build_battery_rows(&d, Lang::En);
        assert_eq!(rows.len(), 11);
        assert_eq!(rows[0].0, "Battery temperature");
        assert_eq!(rows[0].2, "29.5 °C");
        assert_eq!(rows[7].0, "Battery health");
        assert_eq!(rows[7].2, "97.50 %");
        assert_eq!(rows[8].0, "Cycle count");
        assert_eq!(rows[8].2, "42");

        let rows_vi = build_battery_rows(&d, Lang::Vi);
        assert_eq!(rows_vi[0].0, "Nhiệt độ pin");
        assert_eq!(rows_vi[7].0, "Độ bền pin");
    }
}
