//! Chữ của bộ cài.

use lenovo_toolkit_core::lang::Words;

pub const ABOUT: Words = [
    "Trình cài đặt bộ công cụ nhẹ cho laptop Lenovo",
    "Installer for lightweight Lenovo laptop toolkit",
    "Lenovo 笔记本轻量工具箱安装程序",
    "Lenovo 노트북용 경량 도구 설치 프로그램",
    "Lenovo ノート PC 向け軽量ツールのインストーラー",
    "ตัวติดตั้งชุดเครื่องมือขนาดเล็กสำหรับแล็ปท็อป Lenovo",
];
pub const ABOUT_UNINSTALL: Words = [
    "Gỡ cài đặt Lenovo Toolkit khỏi máy tính",
    "Uninstall Lenovo Toolkit from this computer",
    "从此电脑卸载 Lenovo Toolkit",
    "이 컴퓨터에서 Lenovo Toolkit 제거",
    "このパソコンから Lenovo Toolkit をアンインストール",
    "ถอนการติดตั้ง Lenovo Toolkit ออกจากคอมพิวเตอร์นี้",
];
pub const UNINSTALL_TITLE: Words = [
    "Gỡ cài đặt Lenovo Toolkit khỏi máy tính này",
    "Uninstall Lenovo Toolkit from this computer",
    "从此电脑卸载 Lenovo Toolkit",
    "이 컴퓨터에서 Lenovo Toolkit 제거",
    "このパソコンから Lenovo Toolkit をアンインストール",
    "ถอนการติดตั้ง Lenovo Toolkit ออกจากคอมพิวเตอร์นี้",
];
pub const INSTALL_DIR: Words = [
    "Thư mục cài đặt",
    "Installation folder",
    "安装文件夹",
    "설치 폴더",
    "インストール先フォルダー",
    "โฟลเดอร์ติดตั้ง",
];
pub const FOLDER: Words = [
    "Thư mục",
    "Folder",
    "文件夹",
    "폴더",
    "フォルダー",
    "โฟลเดอร์",
];
pub const BROWSE: Words = [
    "Chọn thư mục…",
    "Browse…",
    "浏览…",
    "찾아보기…",
    "参照…",
    "เลือกโฟลเดอร์…",
];
pub const PICK_DIR: Words = [
    "Chọn thư mục cài đặt Lenovo Toolkit",
    "Choose Lenovo Toolkit installation folder",
    "选择 Lenovo Toolkit 安装文件夹",
    "Lenovo Toolkit 설치 폴더 선택",
    "Lenovo Toolkit のインストール先フォルダーを選択",
    "เลือกโฟลเดอร์ติดตั้ง Lenovo Toolkit",
];
pub const START_WITH_WINDOWS: Words = [
    "Khởi động ẩn cùng Windows (Task Scheduler, không chớp cửa sổ)",
    "Start minimized with Windows (Task Scheduler, no console flash)",
    "随 Windows 最小化启动（任务计划程序，不闪窗口）",
    "Windows 시작 시 최소화 상태로 실행(작업 스케줄러)",
    "Windows と同時に最小化で起動 (タスクスケジューラ)",
    "เริ่มแบบย่อพร้อม Windows (Task Scheduler ไม่มีหน้าต่างกะพริบ)",
];
pub const START_MENU: Words = [
    "Tạo lối tắt trong Start Menu",
    "Create Start Menu shortcut",
    "创建开始菜单快捷方式",
    "시작 메뉴에 바로 가기 만들기",
    "スタートメニューにショートカットを作成",
    "สร้างทางลัดในเมนูเริ่ม",
];
pub const DESKTOP: Words = [
    "Tạo lối tắt ngoài Desktop",
    "Create Desktop shortcut",
    "创建桌面快捷方式",
    "바탕 화면에 바로 가기 만들기",
    "デスクトップにショートカットを作成",
    "สร้างทางลัดบนเดสก์ท็อป",
];
pub const LAUNCH: Words = [
    "Mở Lenovo Toolkit sau khi cài xong",
    "Launch Lenovo Toolkit after installation",
    "安装完成后打开 Lenovo Toolkit",
    "설치 후 Lenovo Toolkit 실행",
    "インストール後に Lenovo Toolkit を起動",
    "เปิด Lenovo Toolkit หลังติดตั้งเสร็จ",
];
pub const CHANGES: Words = [
    "Quyền & thay đổi trên máy",
    "Permissions & system changes",
    "权限与系统更改",
    "권한 및 시스템 변경 사항",
    "権限とシステムへの変更",
    "สิทธิ์และการเปลี่ยนแปลงในเครื่อง",
];
pub const UAC_GRANTED: Words = [
    "• Quyền quản trị (UAC): Đã cấp",
    "• Administrator (UAC): Granted",
    "• 管理员权限 (UAC)：已授予",
    "• 관리자 권한(UAC): 허용됨",
    "• 管理者権限 (UAC): 許可済み",
    "• สิทธิ์ผู้ดูแล (UAC): ได้รับแล้ว",
];
pub const UAC_ASKS: Words = [
    "• Quyền quản trị (UAC): Sẽ hỏi khi bấm để ghi thư mục hệ thống / tạo Task",
    "• Administrator (UAC): Will prompt to write system folder / startup task",
    "• 管理员权限 (UAC)：写入系统文件夹或创建启动任务时会询问",
    "• 관리자 권한(UAC): 시스템 폴더에 쓰거나 작업을 만들 때 확인합니다",
    "• 管理者権限 (UAC): システムフォルダーやタスクの変更時に確認します",
    "• สิทธิ์ผู้ดูแล (UAC): จะถามเมื่อต้องเขียนโฟลเดอร์ระบบ / สร้าง Task",
];
pub const UAC_NOT_NEEDED: Words = [
    "• Quyền quản trị (UAC): Không cần (cài trong thư mục người dùng)",
    "• Administrator (UAC): Not required (user folder install)",
    "• 管理员权限 (UAC)：不需要（安装在用户文件夹）",
    "• 관리자 권한(UAC): 필요 없음(사용자 폴더에 설치)",
    "• 管理者権限 (UAC): 不要 (ユーザーフォルダーにインストール)",
    "• สิทธิ์ผู้ดูแล (UAC): ไม่ต้องใช้ (ติดตั้งในโฟลเดอร์ผู้ใช้)",
];
/// `{task}` là tên Scheduled Task.
pub const ADDS_STARTUP: Words = [
    "• Tạo Scheduled Task \"{task}\" chạy thẳng lenovo-toolkit.exe --minimized (HighestAvailable)",
    "• Creates Scheduled Task \"{task}\" launching lenovo-toolkit.exe --minimized (HighestAvailable)",
    "• 创建计划任务 \"{task}\"，随 Windows 启动应用",
    "• 예약된 작업 \"{task}\"을 만들어 앱을 시작합니다",
    "• タスク \"{task}\" を作成してアプリを起動します",
    "• สร้าง Scheduled Task \"{task}\" เพื่อเปิดแอป",
];
pub const NO_STARTUP: Words = [
    "• Không tạo lịch tự khởi động cùng Windows",
    "• No Windows startup task will be created",
    "• 不创建随 Windows 启动的任务",
    "• Windows 시작 작업을 만들지 않습니다",
    "• Windows の起動タスクは作成しません",
    "• ไม่สร้างงานเริ่มพร้อม Windows",
];
pub const REGISTERS: Words = [
    "• Đăng ký gỡ cài đặt trong Windows Settings -> Apps",
    "• Registers uninstall entry in Windows Settings -> Apps",
    "• 在 Windows 设置 -> 应用中登记卸载项",
    "• Windows 설정 -> 앱에 제거 항목을 등록합니다",
    "• Windows の設定 -> アプリにアンインストール項目を登録します",
    "• ลงทะเบียนรายการถอนการติดตั้งใน Windows Settings -> Apps",
];
pub const REMOVES: Words = [
    "• Tắt Lenovo Toolkit, xoá Scheduled Task, lối tắt và mục Settings -> Apps\n(giữ cài đặt người dùng)",
    "• Stops Lenovo Toolkit, removes Scheduled Task, shortcuts and Settings -> Apps entry (keeps user settings)",
    "• 关闭 Lenovo Toolkit，删除计划任务、快捷方式和设置 -> 应用中的条目（保留用户设置）",
    "• Lenovo Toolkit을 종료하고 예약된 작업, 바로 가기, 설정 -> 앱 항목을 삭제합니다(사용자 설정 유지)",
    "• Lenovo Toolkit を終了し、タスク、ショートカット、アプリ一覧の項目を削除します (ユーザー設定は残します)",
    "• ปิด Lenovo Toolkit ลบ Scheduled Task ทางลัด และรายการใน Settings -> Apps (เก็บการตั้งค่าผู้ใช้ไว้)",
];
pub const UNSIGNED: Words = [
    "Bản cài đặt chưa có chữ ký số (Unsigned) · Chỉ tải từ github.com/erikpuw/lenovo-toolkit",
    "Unsigned installer build · Download only from github.com/erikpuw/lenovo-toolkit",
    "安装程序未经数字签名 · 请仅从 github.com/erikpuw/lenovo-toolkit 下载",
    "디지털 서명 없음 · github.com/erikpuw/lenovo-toolkit에서만 받으세요",
    "デジタル署名なし · 入手は github.com/erikpuw/lenovo-toolkit からのみ",
    "ไม่มีลายเซ็นดิจิทัล · ดาวน์โหลดจาก github.com/erikpuw/lenovo-toolkit เท่านั้น",
];
pub const INSTALL: Words = [
    "Cài đặt",
    "Install",
    "安装",
    "설치",
    "インストール",
    "ติดตั้ง",
];
pub const UNINSTALL: Words = [
    "Gỡ cài đặt",
    "Uninstall",
    "卸载",
    "제거",
    "アンインストール",
    "ถอนการติดตั้ง",
];
pub const CLOSE: Words = [
    "Đóng",
    "Cancel",
    "取消",
    "취소",
    "キャンセル",
    "ยกเลิก",
];
pub const FINISH: Words = [
    "Hoàn tất",
    "Finish",
    "完成",
    "마침",
    "完了",
    "เสร็จสิ้น",
];
/// `{app}` là tên kèm phiên bản.
pub const INSTALLED: Words = [
    "Đã cài đặt thành công {app}!",
    "{app} installed successfully!",
    "{app} 安装成功！",
    "{app} 설치를 완료했습니다!",
    "{app} をインストールしました！",
    "ติดตั้ง {app} สำเร็จแล้ว!",
];
pub const UNINSTALLED: Words = [
    "Đã gỡ cài đặt Lenovo Toolkit khỏi máy.",
    "Lenovo Toolkit has been uninstalled.",
    "Lenovo Toolkit 已卸载。",
    "Lenovo Toolkit을 제거했습니다.",
    "Lenovo Toolkit をアンインストールしました。",
    "ถอนการติดตั้ง Lenovo Toolkit แล้ว",
];
/// `{}` là lý do Windows trả về.
pub const UAC_REFUSED: Words = [
    "Đã huỷ xin quyền quản trị (UAC): {}",
    "UAC elevation cancelled: {}",
    "已取消管理员权限请求 (UAC)：{}",
    "관리자 권한 요청이 취소되었습니다(UAC): {}",
    "管理者権限の要求がキャンセルされました (UAC): {}",
    "ยกเลิกการขอสิทธิ์ผู้ดูแล (UAC): {}",
];
