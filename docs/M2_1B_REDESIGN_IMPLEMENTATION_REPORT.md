# M2.1B — รายงานการ Implement Figma UI Redesign

## สถานะ

M2.1B implement เสร็จในขอบเขต frontend visual redesign เท่านั้น โดยยึด checkpoint ก่อนเริ่มงานที่ commit `05fda5e` (`chore: checkpoint M2 before Figma UI redesign`) เป็น baseline การตรวจสอบย้อนหลัง

## หลักฐานและขอบเขต

- อ้างอิง Figma file `TQxE8MKf0UiLEhog4Pxjcj` และ frames `7:509`, `7:680`, `7:348`, `7:3`, `7:152` แบบ read-only
- ใช้ visual language ของ Figma: horizontal top shell 67 px, cream surfaces, terracotta accent, warm borders, compact status badges และ editorial headings
- คงชื่อผลิตภัณฑ์ `อย่าพึ่งโดนเน็ต` และคง functional routes เดิม 4 routes: Dashboard, Game Library, Sessions, Settings
- ไม่คัดลอก sample metrics จาก Figma และไม่ทำให้ PresentMon, monitoring, launching หรือ telemetry กลายเป็นสถานะพร้อมใช้งาน

## ไฟล์ที่สร้างหรือแก้ไข

- `index.html` — shell แนวนอน, route labels, semantic headings, honest states และภาษาไทย
- `src/styles/app.css` — Figma-derived semantic tokens, responsive layout, focus/reduced-motion/accessibility styles
- `src/styles/m2.css` — discovery/profile/dialog primitives และ status treatment
- `src/main.ts` — ปรับ copy ของสถานะให้สอดคล้องกับ shell ภาษาไทย โดยคง IPC เดิม
- `src/m2-ui.ts` — ปรับ copy ปุ่มและ discovery status โดยคง process identity, candidate confidence และ CRUD logic เดิม
- `PROJECT_DESIGN.md`, `IMPLEMENTATION_PLAN.md`, `README.md` — บันทึก shell และ milestone status
- `docs/M2_1B_REDESIGN_IMPLEMENTATION_REPORT.md` — รายงานฉบับนี้

ไม่มีการแก้ Rust modules, Tauri capabilities, IPC contracts, storage schema หรือ security settings

## การตัดสินใจด้านสถาปัตยกรรม

- ใช้ Vanilla TypeScript + Vite ต่อไป ไม่เพิ่ม framework หรือ dependency ใหม่
- สร้าง semantic CSS tokens จากค่าที่สังเกตได้ใน Figma; ไม่ผูกชื่อ implementation กับชื่อสีดิบในแต่ละ component
- ใช้ system-font fallbacks ที่ใกล้เคียง Noto Serif Thai / IBM Plex Sans Thai / IBM Plex Mono เนื่องจากยังไม่มีอนุมัติ license หรือ asset สำหรับ bundle ฟอนต์
- map Figma 5-tab sample ให้เข้ากับ 4 route ที่อนุมัติแล้ว ไม่เพิ่ม Diagnosis/Telemetry/Mod route ใน M2.1B
- รองรับ viewport 1280×1024, 1280×720, 1024×768 และหน้าต่างแคบด้วย wrapping/collapse โดยไม่บังคับ aspect ratio

## Quality gates และคำสั่ง

คำสั่งที่ต้องรันจาก repository root:

```powershell
npm.cmd run lint
npm.cmd run typecheck
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build -- --no-bundle
```

ผลที่สังเกตได้ใน environment ปัจจุบัน:

- `npm.cmd run lint` — PASS (exit 0)
- `npm.cmd run typecheck` — PASS (exit 0)
- `npm.cmd run build` — PASS (Vite 8.4.1; 11 modules transformed)
- `cargo fmt --manifest-path src-tauri/Cargo.toml --check` — PASS
- `cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` — PASS
- `cargo test --locked --manifest-path src-tauri/Cargo.toml` — PASS, 12 passed / 0 failed
- `npm.cmd run tauri build -- --no-bundle` — BLOCKED by `Access is denied` while removing the pre-existing `src-tauri/target/release/game-performance-monitor.exe`; no process with that path was visible to the current user session
- Fallback compile validation: `cargo build --release --locked --manifest-path src-tauri/Cargo.toml --target-dir src-tauri/target-m21b` — PASS
- Fallback runtime validation: launched `src-tauri/target-m21b/release/game-performance-monitor.exe` with `Start-Process` under the current non-elevated user token; process `game-performance-monitor` stayed alive for 5 seconds and was then stopped cleanly

## Runtime และการตรวจด้วยสายตา

Release executable ที่ใช้ตรวจสอบคือ `src-tauri/target/release/game-performance-monitor.exe` และต้องเปิดด้วย normal, non-elevated user token เท่านั้น การทดสอบ window automation ก่อนหน้านี้ยังติดข้อผิดพลาดของเครื่องมือ (`failed to write kernel assets: path not found`) จึงไม่รายงาน screenshot หรือ visual PASS ที่ไม่ได้สังเกตจริง

## สิ่งที่ยังไม่เปลี่ยนและข้อจำกัด

- Start Monitoring ยัง disabled; M3 ยังไม่เริ่ม
- Sessions ยังเป็น honest empty/not-implemented state
- Compatibility panel ยังคงเป็น historical M1.1 evidence ไม่ใช่ live collector health
- ไม่ได้เพิ่ม automated screenshot comparison เพราะไม่มี approved UI test dependency และเครื่องมือควบคุมหน้าต่างยังใช้ไม่ได้
- ฟอนต์อาจมี metric ต่างกันระหว่างเครื่องที่ไม่มีฟอนต์ภาษาไทยตาม preferred stack แต่ layout ใช้ fallback และไม่ดึง asset จากเครือข่าย

## ข้อสรุป

เป็น **Conditional Go** สำหรับการ review M2.1B ในระดับ source/build/runtime หาก quality gates ด้านล่างผ่าน โดยยัง **ไม่ใช่การอนุมัติ M3** และไม่ใช่หลักฐานว่า telemetry หรือ monitoring พร้อมใช้งาน

### ผลการตรวจจริง

