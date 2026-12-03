# M2 Manual UI Acceptance Checklist

สถานะเริ่มต้นของทุกข้อ: **ยังไม่ทดสอบ**

เอกสารนี้ใช้ตรวจรับ M2 ของแอปที่ build แล้วเท่านั้น ไม่รวม M3, telemetry collectors, game launching หรือ monitoring session

## วิธีเปิดแอป

Release executable ล่าสุด:

`D:\Missing-Semester-IT-KMITL\src-tauri\target\release\game-performance-monitor.exe`

เปิดด้วย PowerShell ของผู้ใช้ Windows ปกติ โดยไม่เลือก **Run as administrator**:

```powershell
Start-Process -FilePath 'D:\Missing-Semester-IT-KMITL\src-tauri\target\release\game-performance-monitor.exe'
```

คาดหวัง: หน้าต่างชื่อ `อย่าพึ่งโดนเน็ต` เปิดขึ้นมาโดยไม่แสดง UAC prompt

## Checklist

### M2-01 — Startup และ navigation

ขั้นตอน:

1. เปิด executable ตามคำสั่งด้านบน
2. เปิด `Dashboard`, `Game Library`, `Sessions` และ `Settings` จาก navigation
3. ใช้ browser back/hash navigation ถ้าต้องการทดสอบการเปลี่ยนหน้า

คาดหวัง: แอปเปิดได้, แต่ละหน้าสลับได้, heading และ focus ของหน้าที่เลือกมองเห็นได้, `Settings` แสดง backend connection และ Auto Capture

ผ่านเมื่อ: ไม่มี crash, หน้าค้าง หรือ navigation ไปหน้าผิด

### M2-02 — Dashboard process discovery

ขั้นตอน:

1. อยู่ที่ `Dashboard`
2. รอข้อความ `Loading processes…` เปลี่ยนเป็นจำนวน processes

คาดหวัง: แสดง process discovery status และรายการ process; process ที่ metadata บางส่วนอ่านไม่ได้ยังแสดงได้พร้อมเหตุผล

ผ่านเมื่อ: discovery สำเร็จหรือแสดง error ที่อ่านเข้าใจได้โดยไม่ปิดแอป

### M2-03 — Refresh process list

ขั้นตอน:

1. กด `Refresh`
2. สังเกตสถานะระหว่าง `Scanning processes…` และผลลัพธ์หลัง scan

คาดหวัง: รายการถูกโหลดใหม่และจำนวน candidates/processes อัปเดต

ผ่านเมื่อ: refresh ไม่ทำให้รายการเดิมเสียหายและไม่สร้างค่า telemetry ปลอม

### M2-04 — Candidate confidence และ evidence

ขั้นตอน:

1. เพิ่ม profile ที่มี process name หรือ executable path ที่ตรงกับ process ที่กำลังทำงาน
2. กด `Refresh`
3. ดู `Detected candidates`

คาดหวัง: candidate แสดงระดับ `HIGH`, `MEDIUM`, `LOW` หรือ `AMBIGUOUS` พร้อมหลักฐาน เช่น path/name match, visible window, foreground, parent PID หรือ creation-time availability

ผ่านเมื่อ: confidence อธิบายได้และ foreground application ที่ไม่มี profile ไม่ถูกจัดเป็นเกมอัตโนมัติ

### M2-05 — Minecraft Java process discovery

ขั้นตอน:

1. เปิด Minecraft Java และเข้า local world ให้หน้าต่างเกมทำงานอยู่
2. ตรวจว่า process `javaw.exe` ทำงานอยู่
3. กด `Refresh` ใน Dashboard

คาดหวัง: Minecraft ปรากฏเป็น candidate เมื่อ profile `Minecraft Java Edition` ถูกโหลด; เนื่องจาก `javaw.exe` ใช้ร่วมกับ Java application อื่น อาจแสดง `AMBIGUOUS`

ผ่านเมื่อ: แอปไม่อ้างว่า Java process เป็น Minecraft อย่างแน่นอนโดยไม่มีหลักฐาน path/window ที่เพียงพอ

### M2-06 — Manual process selection โดยไม่มี Game Library profile

ขั้นตอน:

1. ลบหรือไม่สร้าง profile ทดสอบชั่วคราว
2. ใช้ process search ค้นหา process ที่กำลังทำงาน
3. กด `Select` ใน process row ที่มี creation time

คาดหวัง: แอป revalidate PID และ creation time แล้วแสดงว่า process พร้อมสำหรับ Attach & Monitor ใน M3

ผ่านเมื่อ: เลือก process ได้โดยไม่มี profile และ stale/ไม่มี creation time ไม่ถูกยืนยันอย่างเงียบ ๆ

### M2-07 — Game Library Create / Read

ขั้นตอน:

1. ไป `Game Library`
2. กด `Add Game`
3. สร้าง profile แบบ `Manual / attach only` ชื่อ `M2 Test Game`
4. กรอก process name เช่น `notepad.exe` หรือ process ที่มีอยู่จริง
5. กด `Save profile`

คาดหวัง: profile แสดงในรายการ พร้อม launch method, detection rules และ Auto Capture Off

ผ่านเมื่อ: profile ถูกสร้างและอ่านกลับมาได้โดยไม่ต้อง launch เกม

### M2-08 — Game Library Update

ขั้นตอน:

1. กด `Edit` ที่ `M2 Test Game`
2. เปลี่ยนชื่อหรือ detection rule
3. กด `Save profile`
4. เปิด `View profile`

คาดหวัง: ค่าใหม่แสดง, profile ID เดิมยังอยู่ และ launch method ไม่ถูกเปลี่ยนโดยไม่ตั้งใจ

ผ่านเมื่อ: update สำเร็จและข้อมูลเดิมที่ไม่ได้แก้ยังคงอยู่

### M2-09 — Game Library Delete

ขั้นตอน:

1. กด `Remove` ที่ `M2 Test Game`
2. ยืนยันการลบ

คาดหวัง: profile หายจากรายการ แต่ไฟล์เกมหรือ launcher จริงไม่ถูกลบ

ผ่านเมื่อ: เฉพาะ JSON profile ถูกลบและรายการแสดงสถานะสำเร็จ

### M2-10 — Invalid executable path validation

ขั้นตอน:

1. กด `Add Game`
2. เลือก `Direct executable`
3. ใส่ `C:\does-not-exist\game.exe`
4. กด `Save profile`

คาดหวัง: บันทึกไม่สำเร็จและแสดง validation error ว่า executable ต้องเป็น absolute `.exe` ที่มีอยู่จริง

ผ่านเมื่อ: ไม่มี profile เสียถูกสร้าง และแอปยังใช้งานต่อได้

### M2-11 — Persistence หลัง restart

ขั้นตอน:

1. สร้าง profile ทดสอบที่ valid
2. ปิดแอปตามปกติ
3. เปิด executable ใหม่
4. ไปที่ `Game Library`

คาดหวัง: profile เดิมยังอยู่พร้อม ID และค่าที่บันทึกไว้

ผ่านเมื่อ: profile โหลดกลับได้โดยไม่ reset หรือสร้างซ้ำ

### M2-12 — Compatibility status presentation

ขั้นตอน:

1. ดู panel `Compatibility by capability` บน Dashboard หรือ Game Library
2. ตรวจ capability ทั้ง Game Detection, Frame Capture, CPU/RAM, GPU, Network และ Launch Support

คาดหวัง: แสดง `available`, `limited`, `unavailable` หรือ `not tested` แยกต่อ capability พร้อมเหตุผล/provider/test environment และระบุว่าเป็น historical M1.1 findings

ผ่านเมื่อ: ไม่แสดง historical findings เป็น live telemetry และไม่เปลี่ยน unavailable/not-tested เป็นศูนย์

### M2-13 — Loading, empty และ error states

ขั้นตอน:

1. เปิดแอปใหม่และสังเกตระหว่างโหลด
2. ใช้ Game Library ที่ไม่มี profile หรือหลังลบ profile ทดสอบ
3. ทดสอบ invalid path ตาม M2-10
4. หาก backend ไม่พร้อม ให้สังเกต connection error และ retry

คาดหวัง: loading, empty, validation/persistence error และ retry state มีข้อความอธิบาย; ไม่มีหน้าว่างหรือ crash

ผ่านเมื่อ: ทุก state อธิบายการดำเนินการถัดไปได้และไม่มี fabricated data

### M2-14 — Keyboard navigation และ focus

ขั้นตอน:

1. ใช้ `Tab` / `Shift+Tab` จาก navigation ไป controls
2. เปิด Add Game dialog ด้วย keyboard
3. กรอก form, ย้าย focus ระหว่าง fields และยกเลิกด้วยปุ่ม Cancel

คาดหวัง: focus มองเห็นได้, controls ถูกเข้าถึงตามลำดับ, dialog มีปุ่มใช้งานได้ด้วย keyboard และข้อความ error อ่านได้

ผ่านเมื่อ: workflow หลักทำได้โดยไม่ใช้เมาส์เพียงอย่างเดียว

### M2-15 — Scope guard: Auto Capture และ monitoring

ขั้นตอน:

1. ตรวจ `Settings` และ profile detail
2. ตรวจปุ่ม `Start Monitoring`
3. อย่ากด launch หรือเริ่ม monitoring ระหว่าง M2

คาดหวัง: Auto Capture เป็น `Off`, `Start Monitoring` disabled หรือระบุว่าเริ่มใน M3, แอปไม่เก็บ production telemetry และไม่ launch เกม

ผ่านเมื่อ: ไม่มี session, collector หรือ launcher ถูกเริ่มจากการทดสอบ M2

## ข้อมูลที่ผู้ใช้ต้องเตรียม

- Minecraft Java เปิดอยู่ใน local world และปล่อยหน้าต่างเกมไว้ระหว่าง M2-05
- สำหรับ manual profile ไม่ต้องระบุ executable path
- สำหรับทดสอบ `Direct executable` ต้องมีไฟล์ `.exe` ที่มีอยู่จริงและผู้ใช้ยินยอมให้ใช้เป็น test data; ไม่จำเป็นต้องใช้ไฟล์เกมจริง
- สำหรับ validation ใช้ path ที่ไม่มีอยู่จริงตามตัวอย่างได้
- ไม่ต้องเปิด Valorant หรือเกม anti-cheat ใด ๆ

## การเก็บ log เมื่อทดสอบล้มเหลว

ไฟล์ log ล่าสุดอยู่ที่:

`C:\Users\Jirapat Wichaidit\AppData\Local\org.missingsemester.game-performance-monitor\logs\อย่าพึ่งโดนเน็ต.log`

หลังเกิดปัญหา ให้ปิดแอปตามปกติ แล้วคัดลอกบรรทัดท้าย ๆ ของไฟล์ พร้อมระบุ test ID, ขั้นตอนที่ทำ, ข้อความบนหน้าจอ และเวลาที่เกิดเหตุ อย่าส่ง credentials, launcher tokens หรือข้อมูลส่วนตัวอื่น ๆ ใน log

อ่าน 40 บรรทัดล่าสุดด้วย PowerShell:

```powershell
Get-Content -LiteralPath 'C:\Users\Jirapat Wichaidit\AppData\Local\org.missingsemester.game-performance-monitor\logs\อย่าพึ่งโดนเน็ต.log' -Tail 40
```

## Checkpoint strategy

ยังไม่มี commit และยังไม่ควร commit จนกว่าผู้ใช้จะส่งผล manual validation กลับมา วิธี checkpoint ที่ปลอดภัยคือ:

1. เก็บ working tree เดิมไว้ ห้าม `git reset`, `git checkout` หรือ clean ไฟล์
2. บันทึกผลทดสอบเป็นรายการ `M2-01` ถึง `M2-15` พร้อม pass/fail และ timestamp
3. ตรวจ `git diff` และ `git status --short` ก่อนตัดสินใจ commit
4. หากจะ commit ภายหลัง ให้รวมเฉพาะ source/docs ที่ตั้งใจไว้ และตรวจไม่ให้ `profiles.json`, logs, screenshots หรือ credentials จาก user profile เข้า repository
5. ขออนุมัติแยกต่างหากก่อนสร้าง commit

เอกสารนี้ไม่ทำให้ข้อใดเป็นผลผ่านโดยอัตโนมัติ ผลการตรวจรับต้องมาจากการทดสอบด้วยมือของผู้ใช้
