<p align="center">
  <img src="assets/icon.png" width="112" alt="Biểu tượng Lenovo Toolkit">
</p>

<h1 align="center">Lenovo Toolkit</h1>

<p align="center"><b>Ứng dụng nhỏ cho laptop Lenovo chạy Windows.</b></p>

<p align="center">
  Chế độ nguồn, quạt, pin, đèn và phím Fn gom vào một cửa sổ nhẹ nằm ở khay hệ thống.<br>
  Miễn phí, mã nguồn mở, viết bằng Rust.
</p>

<p align="center"><a href="README.md">English</a> · <b>Tiếng Việt</b> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/lenovo-toolkit/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/lenovo-toolkit?label=B%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t" alt="Bản mới nhất" valign="middle"></a></p>

> Đây là dự án không chính thức, không liên kết với Lenovo. Ứng dụng thay đổi thiết lập trong firmware của máy, bạn tự chịu rủi ro khi dùng. Chỉ tải ở mục [Releases](https://github.com/erikpuw/lenovo-toolkit/releases) của kho này.

## Tính năng

| Tính năng | Dùng để làm gì |
|---|---|
| Chế độ nguồn | Chuyển giữa Yên tĩnh, Cân bằng, Hiệu năng, Cực đại và Tùy chỉnh, tùy máy hỗ trợ. Fn+Q vẫn dùng được. Hiệu năng, Cực đại và Tùy chỉnh cần cắm sạc. |
| Chế độ Tùy chỉnh | Tự đặt giới hạn công suất. Ứng dụng cảnh báo khi giá trị rủi ro, và bạn quay về mặc định của Lenovo lúc nào cũng được. |
| Quạt và cảm biến | Xem nhiệt độ, tốc độ quạt, mức dùng CPU, GPU và RAM. |
| Pin | Sạc nhanh, hoặc dừng ở 80% để giữ pin bền. Có sạc pin qua đêm, luôn bật sạc USB và biểu đồ 60 phút gần nhất. |
| Đồ họa và màn hình | Đổi chế độ GPU và tần số quét, ngắt card rời khi không cần. Bấm Fn+R để đổi nhanh tần số quét. |
| Phím và đèn | Chỉnh đèn bàn phím, đèn logo và đèn cổng. Khóa touchpad, phím Fn hoặc phím Windows. Fn+F4 tắt mic, Fn+F9 mở ứng dụng. |
| Thông báo | Hiện một dòng ngắn khi bạn đổi chế độ nguồn, bật tắt mic, touchpad... Loại nào không cần thì tắt đi. Đang chơi game toàn màn hình sẽ không bị che. |
| Phần mềm Lenovo | Tắt Vantage, Legion Zone và Legion Space mà không phải gỡ. |
| Khay hệ thống | Rê chuột vào biểu tượng để xem nhanh thông số, bấm chuột phải để đổi chế độ nguồn. Ứng dụng có thể chạy ẩn cùng Windows. |
| Ngôn ngữ | Tiếng Việt, Anh, Trung (giản thể), Nhật, Hàn và Thái. Đổi ở Cài đặt > Hành vi ứng dụng > Ngôn ngữ, hoặc ở góc trên bên phải của bộ cài. |

## Máy được hỗ trợ

| Nhóm | Dòng máy | Dùng được gì |
|---|---|---|
| Gaming | Legion, LOQ, IdeaPad Gaming | Mọi tính năng mà máy hỗ trợ. |
| Phổ thông | ThinkBook, IdeaPad, Slim, Yoga, XiaoXin, Motobook, Lenovo V | Chế độ tản nhiệt, chế độ sạc pin, luôn bật sạc USB, đèn bàn phím, khóa Fn và tần số quét. |
| ThinkPad | ThinkPad (T, X, P, L, E, Z, X1) | Chế độ nguồn Windows, ngưỡng sạc pin, tần số quét và thông tin máy. |

Máy không hỗ trợ mục nào thì mục đó tự ẩn.

## Ảnh chụp

| | |
|---|---|
| ![Trang chủ](assets/screenshots/home.jpg)<br>**Trang chủ**: cảm biến, chế độ nguồn, pin và đồ họa | ![Pin](assets/screenshots/battery.png)<br>**Pin**: biểu đồ 60 phút, công suất, nhiệt độ và dung lượng |
| ![Cài đặt](assets/screenshots/settings.png)<br>**Cài đặt**: ngôn ngữ, khởi động cùng Windows, thu nhỏ xuống khay | ![Về thiết bị](assets/screenshots/about.jpg)<br>**Về thiết bị**: model, ổ đĩa, pin và mạng |

## Cài đặt

1. Nếu Lenovo Toolkit đang chạy, bấm chuột phải vào biểu tượng ở khay hệ thống rồi chọn Thoát.
2. Tải `lenovo-toolkit-setup-v<ver>-x64.exe` (khoảng 6,4 MB) từ [bản mới nhất](https://github.com/erikpuw/lenovo-toolkit/releases/latest) rồi chạy.
3. Windows sẽ hỏi quyền quản trị vì ứng dụng cần làm việc với driver của Lenovo. Bạn chọn Yes.

Ứng dụng chưa có chữ ký số nên lần đầu mở, SmartScreen có thể báo "Windows protected your PC". Bấm More info rồi chọn Run anyway.

## Dòng lệnh (tùy chọn)

Bộ cài có kèm `lenovo-toolkit-cli`. Vài ví dụ:

```
lenovo-toolkit-cli battery set conservation
lenovo-toolkit-cli power set balance
lenovo-toolkit-cli fan sensors
```

Chạy không kèm tham số để xem đủ các lệnh. Một số lệnh cần mở terminal bằng quyền quản trị.

## Build

Cần Windows x64, Rust bản stable mới và Windows SDK.

```
cargo test --workspace

# Tạo bộ cài trong thư mục dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## Ghi công và giấy phép

Ý tưởng và cách làm việc với phần cứng Lenovo đến từ [LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit) của Bartosz Cichecki và bản do nhóm [LenovoLegionToolkit-Team](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit) duy trì. Xin cảm ơn các tác giả. Bản này do erikpuw viết lại bằng Rust và bỏ bớt nhiều tính năng của họ như macro, tự động hóa và đèn RGB từng phím.

Phát hành theo giấy phép [GNU GPL v3.0](LICENSE).
