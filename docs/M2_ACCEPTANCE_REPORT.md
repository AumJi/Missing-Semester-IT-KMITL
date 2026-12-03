# รายงาน Automated Acceptance และ Final Validation — M2

วันที่ 3 ธันวาคม 2026

## สรุปผล

การตรวจ M2 รอบนี้เสร็จในส่วน automated, backend integration, source inspection และ non-elevated runtime smoke test ผล manual UI ที่ผู้ใช้รายงานก่อนหน้านี้ถูกเก็บตามแหล่งหลักฐานเดิม ส่วน UI ที่ยังไม่มีการควบคุมหน้าต่างจริงจะไม่ถูกสรุปเป็น PASS

ข้อสรุป: **Conditional Acceptance — รอ manual UI verification ที่เหลือ** ก่อนเริ่ม M2.1 Figma UI Redesign ยังไม่พร้อมเริ่ม และยังไม่มีการเริ่ม M3

## Acceptance matrix

| ID | วิธีทดสอบ | ผลจริง | หลักฐาน | สถานะ |
| --- | --- | --- | --- | --- |
| M2-01 | ผู้ใช้เปิดแอปและตรวจ navigation | เปิดและเปลี่ยนหน้าสำเร็จตามรายงานผู้ใช้ | User-reported manual validation ในคำขอ | PASS (user-reported) |
| M2-02 | ผู้ใช้ตรวจ Dashboard discovery | discovery แสดงผลตามรายงานผู้ใช้ | User-reported manual validation ในคำขอ | PASS (user-reported) |
| M2-03 | ผู้ใช้กด Refresh | refresh สำเร็จตามรายงานผู้ใช้ | User-reported manual validation ในคำขอ | PASS (user-reported) |
| M2-04 | Rust detection tests + source inspection | confidence rules, evidence และ Java ambiguity ผ่าน tests; การแสดงผลใน UI จริงยังไม่ได้ควบคุม | `cargo test`: `configured_path_and_window_increase_confidence`, `java_name_match_stays_ambiguous`; source inspection | PARTIAL |
| M2-05 | ตรวจ process จริง + requested Minecraft validation | ใน runtime รอบนี้ไม่พบ `java/javaw/minecraft` process จึงยังไม่ได้ทดสอบ Minecraft ในแอป | PowerShell process inspection; profile JSON มี `javaw.exe` rule | NOT TESTED |
| M2-06 | Rust identity validation tests | PID + creation time validation, stale identity และ invalid PID ผ่าน; UI manual selection ยังไม่ได้ควบคุม | `current_process_identity_is_stable_and_stale_identity_fails`; Tauri IPC tests | PARTIAL |
| M2-07 | ผู้ใช้สร้าง/อ่าน Game Library | สำเร็จตามรายงานผู้ใช้ | User-reported manual validation ในคำขอ | PASS (user-reported) |
| M2-08 | ผู้ใช้แก้ไข Game Library | สำเร็จตามรายงานผู้ใช้ | User-reported manual validation ในคำขอ | PASS (user-reported) |
| M2-09 | ผู้ใช้ลบ Game Library | สำเร็จตามรายงานผู้ใช้ | User-reported manual validation ในคำขอ | PASS (user-reported) |
| M2-10 | Rust validation tests | invalid absolute/nonexistent executable ถูกปฏิเสธ; UI error rendering ยังไม่ได้ควบคุม | `invalid_launch_and_auto_capture_are_rejected`; source inspection | PARTIAL |
| M2-11 | Isolated persistence test + release restart smoke | CRUD reload ใน isolated temp file ผ่าน; profile Minecraft ยังอยู่ใน user `profiles.json`; การอ่านกลับผ่าน UI หลัง restart ยังไม่ได้ควบคุม | `crud_survives_reload`; explicit profile file inspection; runtime startup log | PARTIAL |
| M2-12 | Compatibility backend test + source inspection | capability 6 รายการ, status independence และ historical evidence ผ่าน; UI presentation ยังไม่ได้ควบคุม | `capability_findings_are_independent_and_historical`; source inspection | PARTIAL |
| M2-13 | Source inspection + error-path tests | backend malformed/persistence errors มี tests; loading/empty/error UI states ยังไม่ได้ควบคุม | library tests; frontend source inspection | NOT TESTED (UI) |
| M2-14 | Tooling availability inspection | ไม่มี CUA session, Edge WebDriver, ChromeDriver, Playwright หรือ Puppeteer ที่ใช้ได้ใน environment นี้; keyboard flow จึงยังไม่ได้ทดสอบ | CUA error; `Get-Command` และ `node_modules` inspection | BLOCKED |
| M2-15 | Rust status/security tests + runtime scope inspection | `auto_capture_enabled=false`, Start Monitoring ยัง disabled ตาม source; release runtime เปิดโดยไม่เริ่ม session; การมองเห็นจริงใน UI ยังไม่ได้ควบคุม | app status test, `main.ts`/`index.html` inspection, runtime process/log | PARTIAL |

## User-reported manual evidence

ผลต่อไปนี้มาจากผู้ใช้โดยตรงและไม่ใช่ผลที่ผมทำซ้ำในรอบ automated นี้:

- M2-01 Startup and Navigation — PASS
- M2-02 Process Discovery — PASS
- M2-03 Refresh — PASS
- M2-07 Game Library Create / Read — PASS
- M2-08 Game Library Update — PASS
- M2-09 Game Library Delete — PASS

ผลเหล่านี้ยังคงระบุแหล่งหลักฐานเป็น `user-reported manual validation` ตามข้อกำหนด

## Tooling investigation

เครื่องมือควบคุมหน้าต่างเดิมยังล้มเหลวด้วย:

`failed to write kernel assets: The system cannot find the path specified (os error 3)`

ตรวจทางเลือกโดยไม่ติดตั้ง dependency เพิ่มหรือแก้ Windows settings:

- `msedgedriver`, `chromedriver`, `geckodriver`: ไม่พบใน PATH
- `node_modules`: ไม่พบ Playwright, Puppeteer หรือ Selenium
- Microsoft Edge runtime มีอยู่ แต่ไม่มี WebDriver ที่จับคู่ให้ใช้ได้
- ไม่มี Tauri WebDriver harness ใน repository
- ไม่มี Windows UI Automation harness ที่ผ่านการตั้งค่าและผูกกับแอปนี้

จึงไม่ได้ติดตั้ง testing framework ใหม่ และไม่ได้อ้าง mocked frontend testing เป็น real Tauri end-to-end testing

## Automated quality gates

คำสั่งที่รันจริงจาก repository root:

```powershell
npm.cmd run lint
npm.cmd run typecheck
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build -- --no-bundle
```

ผล:

- lint — PASS
- TypeScript typecheck — PASS
- Vite frontend build — PASS
- Rust fmt check — PASS
- Rust Clippy with warnings denied — PASS
- Rust tests — **12 passed, 0 failed**
- Tauri release build — PASS หลังปิด process เก่าที่ล็อก executable

ครั้งแรกของ release build ได้ `Access is denied` เพราะแอป validation เปิดค้างและล็อกไฟล์ executable ไม่ใช่ compiler failure ผมปิดเฉพาะ process validation แล้ว build ซ้ำสำเร็จ

## Runtime validation

Executable ที่ใช้:

`D:\Missing-Semester-IT-KMITL\src-tauri\target\release\game-performance-monitor.exe`

คำสั่งเปิด:

```powershell
Start-Process -FilePath 'D:\Missing-Semester-IT-KMITL\src-tauri\target\release\game-performance-monitor.exe'
```

ผลจริง:

- process เปิดสำเร็จและยังทำงานอยู่
- `MainWindowTitle`: `อย่าพึ่งโดนเน็ต`
- `MainWindowHandle` ถูกสร้างจริง
- log เพิ่มข้อความ `Application foundation initialized`
- token เป็น `Medium Mandatory Level`
- Administrators group เป็น `Group used for deny only`
- ไม่พบ UAC prompt และไม่มี automatic elevation
- ใน runtime รอบนี้ไม่พบ Minecraft process จึงไม่อ้างว่า M2-05 ผ่าน

การตรวจนี้ยืนยัน startup/window/native initialization แต่ยังไม่ใช่ full UI end-to-end เพราะไม่มี WebView automation ที่ใช้งานได้

## Test data และความปลอดภัย

ไฟล์ user profile ที่ตรวจพบมีเฉพาะ `Minecraft Java Edition` แบบ manual, `javaw.exe`, `auto_capture=false` ไม่มี executable path หรือ credentials การตรวจไม่ได้แก้ game files, launcher, Windows security, ETW permissions, process memory, DLL, hooks หรือ anti-cheat

สำหรับ M2-05 ที่ยังค้าง ผู้ใช้ต้องเปิด Minecraft Java เข้า local world และปล่อยหน้าต่างเกมไว้ จากนั้นกด Dashboard `Refresh` แล้วตรวจ candidate ที่มี `javaw.exe` และ window title `Minecraft 26.3` ด้วยตนเอง ห้ามใช้ Valorant

## ข้อจำกัดและ manual work ที่เหลือ

ผู้ใช้ต้องตรวจด้วยมือ:

1. M2-04 candidate evidence ที่แสดงใน UI
2. M2-05 Minecraft Java candidate
3. M2-06 manual selection โดยไม่มี profile
4. M2-10 validation message ใน dialog
5. M2-11 profile reload หลังปิด/เปิดแอป
6. M2-12 compatibility panel
7. M2-13 loading, empty และ error states
8. M2-14 keyboard navigation/focus
9. M2-15 ปุ่ม Start Monitoring disabled และ Auto Capture Off

ใช้ขั้นตอนใน [M2 Manual UI Acceptance Checklist](M2_MANUAL_UI_ACCEPTANCE_CHECKLIST.md) และรายงาน `M2-xx`, actual result, timestamp และ log tail หากพบปัญหา

Log:

`C:\Users\Jirapat Wichaidit\AppData\Local\org.missingsemester.game-performance-monitor\logs\อย่าพึ่งโดนเน็ต.log`

ไม่มี screenshot จาก automated UI เพราะไม่มีเครื่องมือควบคุมหน้าต่างที่ใช้งานได้ใน environment นี้

## Bugs และการแก้ไข

ไม่พบ M2 defect จาก automated/backend/runtime checks รอบนี้ จึงไม่มี source fix เพิ่มและไม่มี regression test เพิ่มในรอบนี้

## Git checkpoint ก่อน redesign

Git status เป็น working tree ที่มีไฟล์ M1/M2 และเอกสารที่ยัง untracked ตามสถานะเดิม ไม่มี commit ใหม่ ไม่มี `git reset`, `git checkout` หรือ cleanup การเปลี่ยนแปลงใด ๆ

Checkpoint ที่ปลอดภัยก่อน M2.1:

1. รับผล manual M2 ที่เหลือให้ครบก่อน
2. ตรวจ `git diff` และ `git status --short`
3. แยก profile JSON, logs, screenshots และ credentials ออกจาก commit
4. ทำ commit เฉพาะเมื่อผู้ใช้อนุมัติอย่างชัดแจ้ง

## Recommendation

M2 มีหลักฐาน automated และ runtime เพียงพอสำหรับ **Conditional Acceptance** แต่ยังไม่ควรเริ่ม M2.1 Figma UI Redesign จนกว่าจะได้ผล manual UI ที่เหลือ โดยเฉพาะ M2-05 และ M2-14

หยุดที่ validation นี้และรอผล manual test/approval จากผู้ใช้
