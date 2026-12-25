<p align="center">
  <img src="assets/icon.png" width="112" alt="ไอคอน Lenovo Toolkit">
</p>

<h1 align="center">Lenovo Toolkit</h1>

<p align="center"><b>แอป Windows ขนาดเล็กสำหรับแล็ปท็อป Lenovo</b></p>

<p align="center">
  โหมดพลังงาน พัดลม แบตเตอรี่ ไฟ และปุ่ม Fn รวมอยู่ในหน้าต่างเบา ๆ ที่อยู่ในถาดระบบ<br>
  ฟรี โอเพนซอร์ส เขียนด้วย Rust
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <b>ไทย</b> · <a href="https://github.com/erikpuw/lenovo-toolkit/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/lenovo-toolkit?label=%E0%B8%A5%E0%B9%88%E0%B8%B2%E0%B8%AA%E0%B8%B8%E0%B8%94" alt="รุ่นล่าสุด" valign="middle"></a></p>

> โปรเจกต์นี้ไม่เป็นทางการและไม่เกี่ยวข้องกับ Lenovo แอปจะเปลี่ยนการตั้งค่าในเฟิร์มแวร์ของเครื่อง ผู้ใช้ต้องรับความเสี่ยงเอง ดาวน์โหลดจาก [Releases](https://github.com/erikpuw/lenovo-toolkit/releases) ของที่เก็บนี้เท่านั้น

## ความสามารถ

| ความสามารถ | ทำอะไรได้ |
|---|---|
| โหมดพลังงาน | สลับระหว่าง เงียบ สมดุล ประสิทธิภาพ เอ็กซ์ตรีม และกำหนดเอง ตามที่เครื่องรองรับ ปุ่ม Fn+Q ยังใช้ได้ โหมดประสิทธิภาพ เอ็กซ์ตรีม และกำหนดเองต้องเสียบปลั๊ก |
| โหมดกำหนดเอง | ตั้งขีดจำกัดกำลังไฟเอง แอปจะเตือนเมื่อค่ามีความเสี่ยง และกลับไปใช้ค่าเริ่มต้นของ Lenovo ได้ทุกเมื่อ |
| พัดลมและเซ็นเซอร์ | ดูอุณหภูมิ ความเร็วพัดลม และการใช้งาน CPU, GPU และ RAM |
| แบตเตอรี่ | ชาร์จเร็ว หรือหยุดที่ 80% เพื่อถนอมแบตเตอรี่ มีการชาร์จข้ามคืน จ่ายไฟ USB ตลอดเวลา และกราฟ 60 นาทีที่ผ่านมา |
| กราฟิกและจอภาพ | เปลี่ยนโหมด GPU และอัตรารีเฟรช หรือหยุดการ์ดจอแยกเมื่อไม่ได้ใช้ กด Fn+R เพื่อสลับอัตรารีเฟรช |
| ปุ่มและไฟ | ปรับไฟคีย์บอร์ด โลโก้ และพอร์ต ล็อกทัชแพด ปุ่ม Fn หรือปุ่ม Windows กด Fn+F4 เพื่อปิดไมค์ และ Fn+F9 เพื่อเปิดแอป |
| การแจ้งเตือน | มีข้อความสั้น ๆ เมื่อเปลี่ยนโหมดพลังงาน ไมค์ ทัชแพด และอื่น ๆ ปิดแยกแต่ละแบบได้ และไม่บังเกมเต็มจอ |
| ซอฟต์แวร์ Lenovo | ปิดใช้งาน Vantage, Legion Zone และ Legion Space โดยไม่ต้องถอนการติดตั้ง |
| ถาดระบบ | ชี้เมาส์ที่ไอคอนเพื่อดูสถานะ คลิกขวาเพื่อเปลี่ยนโหมดพลังงาน ตั้งให้แอปเริ่มแบบซ่อนพร้อม Windows ได้ |
| ภาษา | ไทย อังกฤษ เวียดนาม จีนตัวย่อ ญี่ปุ่น และเกาหลี เปลี่ยนได้ที่ การตั้งค่า > การทำงานของแอป > ภาษา หรือที่มุมขวาบนของตัวติดตั้ง |

## เครื่องที่รองรับ

| กลุ่ม | รุ่น | ใช้อะไรได้บ้าง |
|---|---|---|
| เกมมิ่ง | Legion, LOQ, IdeaPad Gaming | ทุกความสามารถที่เครื่องรองรับ |
| ทั่วไป | ThinkBook, IdeaPad, Slim, Yoga, XiaoXin, Motobook, Lenovo V | โหมดระบายความร้อน โหมดชาร์จแบตเตอรี่ จ่ายไฟ USB ตลอดเวลา ไฟคีย์บอร์ด ล็อก Fn และอัตรารีเฟรช |
| ThinkPad | ThinkPad (T, X, P, L, E, Z, X1) | โหมดพลังงานของ Windows ขีดจำกัดการชาร์จ อัตรารีเฟรช และข้อมูลเครื่อง |

ตัวเลือกที่เครื่องไม่รองรับจะไม่แสดง

## ภาพหน้าจอ

| | |
|---|---|
| ![หน้าหลัก](assets/screenshots/home.jpg)<br>**หน้าหลัก**: เซ็นเซอร์ โหมดพลังงาน แบตเตอรี่ และกราฟิก | ![แบตเตอรี่](assets/screenshots/battery-en.png)<br>**แบตเตอรี่**: กราฟ 60 นาที กำลังไฟ อุณหภูมิ และความจุ |
| ![การตั้งค่า](assets/screenshots/settings.png)<br>**การตั้งค่า**: ภาษา เริ่มพร้อม Windows ย่อลงถาดระบบ | ![เกี่ยวกับอุปกรณ์](assets/screenshots/about.jpg)<br>**เกี่ยวกับอุปกรณ์**: รุ่น พื้นที่จัดเก็บ แบตเตอรี่ และเครือข่าย |

## การติดตั้ง

1. ถ้า Lenovo Toolkit เปิดอยู่ ให้คลิกขวาที่ไอคอนในถาดระบบแล้วเลือก ออก
2. ดาวน์โหลด `lenovo-toolkit-setup-v<ver>-x64.exe` (ประมาณ 6.4 MB) จาก[รุ่นล่าสุด](https://github.com/erikpuw/lenovo-toolkit/releases/latest) แล้วเปิดไฟล์
3. Windows จะขอสิทธิ์ผู้ดูแลระบบ เพราะแอปต้องทำงานกับไดรเวอร์ของ Lenovo ให้เลือก ใช่ (Yes)

แอปยังไม่ได้ลงลายเซ็นดิจิทัล ครั้งแรก SmartScreen อาจแสดง "Windows protected your PC" ให้คลิก ข้อมูลเพิ่มเติม (More info) แล้วเลือก เรียกใช้ต่อไป (Run anyway)

## บรรทัดคำสั่ง (ไม่บังคับ)

ตัวติดตั้งมี `lenovo-toolkit-cli` มาให้ด้วย ตัวอย่าง:

```
lenovo-toolkit-cli battery set conservation
lenovo-toolkit-cli power set balance
lenovo-toolkit-cli fan sensors
```

เรียกใช้โดยไม่ใส่อาร์กิวเมนต์เพื่อดูคำสั่งทั้งหมด บางคำสั่งต้องใช้เทอร์มินัลที่มีสิทธิ์ผู้ดูแลระบบ

## บิลด์

ต้องมี Windows x64, Rust รุ่น stable ล่าสุด และ Windows SDK

```
cargo test --workspace

# สร้างตัวติดตั้งไว้ใน dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## เครดิตและสัญญาอนุญาต

แนวคิดและวิธีทำงานกับฮาร์ดแวร์ Lenovo มาจาก [LenovoLegionToolkit](https://github.com/BartoszCichecki/LenovoLegionToolkit) ของ Bartosz Cichecki และเวอร์ชันที่ [LenovoLegionToolkit-Team](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit) ดูแลอยู่ ขอขอบคุณผู้พัฒนาทุกท่าน เวอร์ชันนี้ erikpuw เขียนใหม่ด้วย Rust และตัดความสามารถหลายอย่างออก เช่น มาโคร ระบบอัตโนมัติ และไฟ RGB รายปุ่ม

เผยแพร่ภายใต้ [GNU GPL v3.0](LICENSE)
