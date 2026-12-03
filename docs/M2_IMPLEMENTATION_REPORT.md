# รายงานการพัฒนา M2 — Process Discovery และ Game Library

วันที่ 3 ธันวาคม 2026 · ผลงานตามขอบเขต M2 เท่านั้น

## สรุปผล

แอปค้นหา Windows processes ด้วย Win32 API, แสดง candidate ที่ตรงกับ profile พร้อม confidence และหลักฐาน, ให้เลือก process ใดก็ได้โดยยืนยัน PID กับ creation time อีกครั้ง และจัดการ Game Library แบบ local JSON ได้ การเลือก process ยังไม่เริ่ม monitoring และการตั้งค่า launch ยังไม่เรียกเกมจริง ผล compatibility เป็นหลักฐานย้อนหลังจาก M1.1 ไม่ใช่ telemetry ปัจจุบัน

ตัว release build ผ่านและเปิดหน้าต่างชื่อ **อย่าพึ่งโดนเน็ต** ภายใต้ Windows token ระดับ Medium โดยไม่มีสิทธิ์ Administrators ที่ใช้งานอยู่ Automated checks ผ่าน แต่การกดใช้งาน UI จริงและภาพหน้าจอยังไม่ยืนยัน เพราะเครื่องมือ computer-use เริ่ม session ไม่สำเร็จ รายการนี้เป็นข้อจำกัดของการตรวจรับ ไม่ใช่ผลว่า UI ใช้งานไม่ได้

## สิ่งที่พัฒนาและโครงสร้าง

| ส่วน | การทำงาน |
| --- | --- |
| `src-tauri/src/discovery.rs` | Tool Help process snapshot, `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`, `GetProcessTimes`, `QueryFullProcessImageNameW`, `EnumWindows`, foreground association และการยืนยัน PID + creation time |
| `src-tauri/src/detection.rs` | จับคู่ profile กับ process จาก path/name และคำนวณ confidence อย่างชัดเจน |
| `src-tauri/src/library.rs` | Profile schema v1, UUID, validation, CRUD, JSON ใน per-user local app data, atomic replacement แบบ write-through |
| `src-tauri/src/compatibility.rs` | สถานะราย capability จาก M1.1 พร้อมเหตุผลและ provenance ที่ระบุเป็น historical |
| `src-tauri/src/commands.rs` | Tauri IPC แบบ typed พร้อม structured `{code, message}` errors |
| `src/m2-ui.ts`, `src/services/m2.ts`, `src/styles/m2.css` | Candidate list, process search/selection, Game Library form และ compatibility panel โดยใช้ Vanilla TypeScript |

M1 navigation, status command และ design identity เดิมยังอยู่ `Start Monitoring` ถูกปิดใช้งาน เพราะ M3 ยังไม่เริ่ม ตัว frontend ไม่เข้าถึง Win32, filesystem หรือ shell โดยตรง

## Process discovery และ identity

แต่ละรายการมี `pid`, `creation_ts_ms`, `executable_name`, `executable_path`, `parent_pid`, `window_title`, `is_foreground`, `discovered_ts_ms` และ error codes แยกสำหรับการเปิด process, อ่าน path และอ่านเวลาเริ่ม เมื่อ Windows ไม่อนุญาตให้เข้าถึง ค่า metadata นั้นเป็น `null` พร้อมเหตุผล ไม่แทนด้วยศูนย์ Discovery ไม่ล้มทั้งชุดเพราะ process รายเดียวเปิดไม่ได้ และไม่มีการขอ `PROCESS_VM_READ`, `PROCESS_VM_WRITE` หรือ `PROCESS_ALL_ACCESS`

การเลือก process เรียก `validate_process_identity(pid, creation_ts_ms)` ซึ่ง enumerate ใหม่และเทียบเวลาเริ่ม หาก process หายไป, PID ถูกใช้ใหม่ หรือเวลาเริ่มอ่านไม่ได้ จะคืน error แทนการยืนยันผิด รายการที่ไม่มี creation time แสดงได้แต่ปุ่ม Select ถูกปิด Parent PID เป็นเพียง metadata ไม่ถือว่า parent ยังอยู่หรือเป็นเกมเดียวกัน Window title แสดงชั่วคราวใน UI และไม่ถูกบันทึกลง Game Library

## กฎ candidate และ confidence

ระบบจะเสนอ candidate เฉพาะ process ที่ตรงกับกฎ `process_names` หรือ `executable_path` ของ profile ที่ผู้ใช้ตั้งไว้ จึงไม่จัดทุก foreground application เป็นเกม:

| ระดับ | เงื่อนไขเริ่มต้น |
| --- | --- |
| High | path ตรง profile, มีหน้าต่างที่มองเห็น และยืนยัน creation time ได้ |
| Medium | path ตรง หรือ name ตรงพร้อมหน้าต่างที่มองเห็น และยืนยัน creation time ได้ |
| Low | name ตรงเพียงอย่างเดียวโดยไม่มีหน้าต่าง หรือ creation time ไม่พร้อม |
| Ambiguous | หลาย profile ตรง process เดียว หรือ `javaw.exe` ตรงเพียงชื่อโดยไม่มี path ที่ยืนยันได้ |

หลักฐานประกอบ confidence ถูกส่งเป็นรายการข้อความ เช่น path/name match, visible window, foreground, parent PID และเวลาเริ่มที่ขาดหาย กฎ foreground หรือ parent PID อย่างเดียวไม่สร้าง candidate Launcher process ไม่ถูกถือว่าเป็น target game โดยอัตโนมัติ ผู้ใช้ยังเลือก process ใดก็ได้จากรายการค้นหาโดยไม่ต้องมี profile

## Game Library และ persistence

Profile v1 มี `schema_version`, UUID `id`, `display_name`, `launch` (`method`, `executable`, `uri`, `arguments[]`), `detection` (`process_names[]`, `executable_path`), `monitoring.auto_capture`, `created_ts_ms` และ `updated_ts_ms` ค่าของเวลาทั้งหมดเป็น UTC Unix epoch milliseconds การแก้ไขรักษา ID และเวลา created เดิม

`manual` ไม่ต้องระบุ executable; `direct_executable` และ `configured_launcher` ต้องระบุ absolute path ของ `.exe` ที่มีอยู่จริง Arguments เป็น array แยก ไม่รวมเป็นคำสั่ง shell `uri` อยู่ใน schema เผื่อ migration แต่ถูกปฏิเสธใน M2 เพราะยังไม่มี allowlist และ execution contract ที่อนุมัติไว้สำหรับ M3 Auto Capture ต้องเป็น `false` ใน M2 Detection path ต้องเป็น absolute; ชื่อ process ต้องเป็นชื่อ `.exe` และไม่มี path separator ไม่มีการเก็บ launcher credentials

ไฟล์ `profiles.json` อยู่ใน Tauri `app_local_data_dir()` ไม่ใช้โฟลเดอร์โปรแกรม การแก้ไข serialize ผ่าน `Mutex`, เขียนไฟล์ชั่วคราว, `flush` + `sync_all`, แล้ว `MoveFileExW` ด้วย `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH` ถ้าอ่าน JSON ไม่ได้, schema ไม่รองรับ, ID ซ้ำ หรือเขียนล้มเหลว จะคืน error และคงไฟล์เดิมไว้ ไม่ reset library เงียบ ๆ การลบ profile ไม่ลบไฟล์เกม หาก Windows หา per-user app data ไม่ได้ คำสั่ง library คืน error และไม่ fallback ไป temp directory

## Compatibility และ IPC

Capability หกตัวแยกกันคือ Game Detection, Frame Capture, CPU/RAM, GPU, Network และ Launch Support แต่ละตัวมี `status`, `reason`, `evidence_source`, `test_environment`, `provider` และ `last_verified_ts_ms` แบบ nullable ค่าที่แสดงเป็น **historical M1.1 findings**: frame capture unavailable ใน token ที่เคยทดสอบเพราะ ETW access denied; CPU/RAM available ในสองเป้าหมายของ PoC; GPU limited; Network และ Launch not tested ไม่มีการแสดงผลเหล่านี้เป็น live telemetry หรือคำรับรองความเข้ากันได้ของเกมใดเกมหนึ่ง ดู [รายงาน M1.1](TELEMETRY_FEASIBILITY_REPORT.md) สำหรับรายละเอียด

IPC commands: `list_running_processes`, `discover_game_processes`, `validate_process_identity`, `get_game_profiles`, `get_game_profile`, `validate_game_profile`, `create_game_profile`, `update_game_profile`, `delete_game_profile`, `get_compatibility_status` รวมกับ M1 `get_app_status` Tauri capabilities อนุญาตเฉพาะ bundled local `main` window ไม่มี filesystem/shell plugin permission หรือ remote-origin permission Discovery และ identity validation ใช้ `spawn_blocking`

## สภาพแวดล้อมและคำสั่งตรวจ

เครื่องเดียวกับ [M1.1](TELEMETRY_FEASIBILITY_REPORT.md): Windows 11 x64 build 26300, AMD Ryzen 7 8845HS, RAM ประมาณ 31.31 GiB, NVIDIA RTX 4060 Laptop GPU และ Radeon 780M เครื่องมือใน shell รอบนี้รายงาน `rustc 1.100.1`, `cargo 1.100.1`, Node.js `v26.13.0`, npm `12.2.3` เนื่องจาก shell ไม่ได้ใส่ Cargo ใน PATH จึงเติม `C:\Users\Jirapat Wichaidit\.cargo\bin` เฉพาะ process ของแต่ละคำสั่ง ไม่แก้ system settings

คำสั่งที่รันจาก repository root:

```powershell
$env:Path='C:\Users\Jirapat Wichaidit\.cargo\bin;'+$env:Path
npm.cmd run lint
npm.cmd run typecheck
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build -- --no-bundle
```

ผลที่สังเกต: lint, typecheck, Vite production build, `cargo fmt --check`, Clippy แบบ deny warnings และ Rust tests ผ่าน Tests รวม **12 passed, 0 failed** ครอบคลุม process enumeration/identity ปัจจุบันกับ stale PID/timestamp, foreground non-game, Java ambiguity, confidence path/window, Game Library CRUD และ reload, corrupted JSON preservation, unsupported schema, persistence failure, validation, capability independence/historical status และ IPC security ของ main/other window กับ remote origin Release build ผ่านและสร้าง `src-tauri/target/release/game-performance-monitor.exe`

เปิด executable ที่ build แล้วใน interactive session 1: process PID 46528 ยังทำงานหลังเปิด และมี `MainWindowHandle` 1117646 พร้อม `MainWindowTitle` เป็นชื่อผลิตภัณฑ์ `whoami /groups` ของ session ที่เปิดแอปมี `Medium Mandatory Level`; Administrators เป็น `Group used for deny only` ไม่มี automatic elevation จากนั้นปิด process ทดสอบด้วย `Stop-Process -Id 46528` สำเร็จ การปิดแบบปุ่มหน้าต่างยังไม่ได้ทดสอบ

หลัง build source ล่าสุดอีกครั้ง ได้เปิด executable ซ้ำเป็น PID 4152 และพบว่า process ยังอยู่พร้อม `MainWindowHandle` 1314260 จาก `Get-Process` ก่อนปิดด้วย `Stop-Process -Id 4152` รอบนี้ `MainWindowTitle` ว่างขณะเปิดด้วย `-WindowStyle Hidden` จึงไม่ใช้รอบนี้ยืนยันชื่อหน้าต่างหรือเนื้อหาที่ render

## ผลตรวจ UI และภาพหน้าจอ

Automated frontend checks ยืนยันว่า TypeScript และ assets build ได้ และ runtime สร้างหน้าต่าง Tauri ได้ เครื่องมือ computer-use ไม่เริ่ม session เนื่องจาก `failed to write kernel assets: The system cannot find the path specified (os error 3)` แม้ reset แล้ว retry ดังนั้น **ยังไม่ได้ตรวจด้วยการคลิกจริง** สำหรับ Dashboard rendering, process search/selection, Game Library dialog/CRUD, keyboard focus, empty/error states และ compatibility display ไม่มี screenshot ที่ยืนยันได้ในรอบนี้ การทดสอบ backend/IPC ไม่แทนการทดสอบ UI เหล่านี้

## ความปลอดภัย ข้อจำกัด และความเสี่ยงที่เหลือ

- ไม่มีการอ่าน memory contents, injection, overlay, anti-cheat bypass, administrator elevation, การแก้ Windows security/ETW settings หรือการเริ่ม monitoring/launching เกม
- ชื่อ path/name ของ process ไม่พิสูจน์ว่าเป็นเกมจริง Window association เป็น snapshot และอาจเปลี่ยนก่อนผู้ใช้กด Select; identity จึงถูก revalidate แต่ยังไม่สร้าง session
- PID + creation time ใน contract ใช้ความละเอียด milliseconds ตามสเปก `ts_ms`; เวลาเริ่มจริงของ Windows ละเอียดกว่า จึงยังมีความเสี่ยงเชิงทฤษฎีหาก PID reuse ภายใน millisecond เดียว M3 ควรเก็บ FILETIME ticks ภายในระหว่าง session ด้วย
- Test ของ inaccessible process และ process exit ระหว่าง snapshot ครอบคลุมด้วยการจัดการ error ในโค้ด แต่ยังไม่มี deterministic integration fixture ที่ทำให้ Windows คืน permission error แบบตั้งใจ
- M2 ยังไม่ได้ทดสอบการค้นหา Minecraft Java ใน UI รอบนี้ และไม่ได้ยืนยัน behavior ของ Valorant หรือเกม anti-cheat
- URI launcher, การยืนยัน target หลัง launcher handoff, Windows 10, schema migration ไป v2, full-app performance benchmark และ UI interaction test ยังเปิดอยู่
- ค่าจาก M1.1 ยังคงมีข้อจำกัดเดิม: PresentMon/ETW No-Go ใน token ที่ทดสอบ, NVIDIA power sensor ค่า 588.206 W น่าสงสัย, AMD ADLX shutdown blocker, Intel และ Network Not Tested ไม่เปลี่ยนผลโดยไม่มีหลักฐานใหม่

## แผน M3 ที่เสนอ (ยังไม่เริ่ม)

1. ยืนยัน UI flows ของ M2 บนเครื่องที่ computer-use ใช้งานได้ หรือให้ผู้ใช้ตรวจด้วย checklist ก่อนรับ milestone เต็มรูปแบบ
2. ออกแบบ session state machine ที่มีหนึ่ง active session, PID + creation time revalidation, cancellation-safe stop และ interrupted recovery
3. ทำ Attach & Monitor จาก process ที่เลือก และทดสอบ process exit/PID reuse
4. ทำ direct executable และ configured launcher launch โดยแยก executable arguments; กำหนด URI policy ก่อนรองรับ URI
5. รอ target process จริงหลัง launcher handoff พร้อม timeout, ambiguity resolution และ failure states; ไม่เริ่ม collector M4
6. เพิ่ม schema/IPC tests, lifecycle tests, UI manual validation และ build/runtime checks อีกครั้ง

**หยุดที่ M2 และรออนุมัติ M3 โดยชัดแจ้ง**

## ผล validation เพิ่มเติม

การทดสอบ automated และ runtime รอบสุดท้ายถูกรายงานแยกใน [M2 acceptance report](M2_ACCEPTANCE_REPORT.md) โดยไม่เปลี่ยนขอบเขต M2 และไม่เริ่ม M3 หรือ M2.1
