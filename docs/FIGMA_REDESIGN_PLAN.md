# M2.1A — Figma UI Redesign Analysis and Planning

วันที่ 3 ธันวาคม 2026 · อ่านและวางแผนเท่านั้น

## 1. สถานะการเข้าถึง Figma

เข้าถึง Figma MCP server สำเร็จแบบ **read-only** ผ่านไฟล์:

<https://www.figma.com/design/TQxE8MKf0UiLEhog4Pxjcj/Untitled?node-id=0-1>

Figma session ใช้สำหรับการอ่านไฟล์เท่านั้น ไม่มีการแก้ไข node, variables, styles หรือ assets และไม่มีการสร้างไฟล์หรือ branch ใหม่

Root canvas ที่ตรวจคือ `Page 1`, node `0:1` มี top-level frames 5 รายการ:

| Frame | Node ID | ขนาด | สิ่งที่ตรวจพบ |
| --- | --- | --- | --- |
| 01 · Live Monitor & Capture (16:9) | `7:509` | 1280×1024 | live session hero, 3 summary metrics, collector status, hotkey/privacy tip |
| 02 · Diagnosis Report (16:9) | `7:680` | 1280×1024 | verdict, confidence, evidence timeline, prioritized fixes |
| 03 · Mod Inspector - Deadlock (16:9) | `7:348` | 1280×1024 | read-only `.vpk` scan, patch status, A/B comparison |
| 04 · Session History (16:9) | `7:3` | 1280×1022.5 | before/after summary and session history table |
| 05 · Advance Telemetry & Snapshots (16:9) | `7:152` | 1280×1024 | six telemetry cards/graphs and six lag snapshot cards |

ภาพอ้างอิงที่อ่านจาก MCP:

- [Live Monitor frame `7:509`](https://www.figma.com/design/TQxE8MKf0UiLEhog4Pxjcj/Untitled?node-id=7-509)
- [Diagnosis Report frame `7:680`](https://www.figma.com/design/TQxE8MKf0UiLEhog4Pxjcj/Untitled?node-id=7-680)
- [Mod Inspector frame `7:348`](https://www.figma.com/design/TQxE8MKf0UiLEhog4Pxjcj/Untitled?node-id=7-348)
- [Session History frame `7:3`](https://www.figma.com/design/TQxE8MKf0UiLEhog4Pxjcj/Untitled?node-id=7-3)
- [Advance Telemetry frame `7:152`](https://www.figma.com/design/TQxE8MKf0UiLEhog4Pxjcj/Untitled?node-id=7-152)

Figma file มี frames และ layers ที่ตั้งชื่อเหมือน components เช่น `Button - COMPONENT: button-outlined` และ `Status - COMPONENT: badge-error` แต่การอ่านไฟล์พบ `COMPONENT`, `COMPONENT_SET` และ `INSTANCE` จริงเป็นศูนย์ จึงถือเป็น naming convention ของ frame ในไฟล์นี้ ไม่ใช่ component library ที่ผูกกับ implementation

## 2. Visual identity ที่ตรวจพบ

ภาพรวมเป็น desktop diagnostic instrument ที่ใช้พื้นผิว cream, เส้นขอบบาง, ตัวอักษร editorial และ accent สี terracotta/gold มีความหนาแน่นข้อมูลสูงแต่แบ่งเป็น card และ section ชัดเจน ไม่มี neon, gradient หรือ glow เด่นชัด

Header เป็น horizontal application shell สูง 67 px มี brand ซ้าย, tab navigation กลาง และ privacy badge `ไม่ยุ่งกับตัวเกม` พร้อม settings button ขวา Navigation ใน Figma มี 5 tabs:

1. `ตรวจจับสด`
2. `ผลวินิจฉัย`
3. `กราฟข้อมูล`
4. `Mod (Deadlock)`
5. `ประวัติ`

Figma brand text คือ `LagLens` และ subtitle `หมอแลค · Windows` ซึ่งขัดกับ product invariant ที่กำหนดชื่อ **อย่าพึ่งโดนเน็ต** การ redesign ต้องใช้ visual language จาก Figma แต่ยังต้องรักษาชื่อผลิตภัณฑ์ตาม specification จนกว่าจะมีการอนุมัติเปลี่ยนชื่อแยกต่างหาก

## 3. Layout และ information hierarchy

ค่าที่ตรวจได้จาก node properties:

- Design viewport หลัก: `1280×1024` หรือสัดส่วน 16:9
- Header: สูง `67 px`, padding ซ้าย/ขวา `24 px`, บน/ล่าง `12 px`
- Workspace: เริ่มที่ `y=67`, padding `24 px`
- Vertical section gap ที่ตรวจในหลายเฟรม: `24 px`
- 7/5 split: ซ้าย `708.67 px`, ขวา `499.33 px`, ช่องว่าง 24 px
- 6/6 split: ซ้ายและขวา `604 px`, ช่องว่าง 24 px
- Full-width history content: `1232 px` ภายใน workspace padding 24 px
- Header tablist สูง `42 px`; tab สูง `32 px`

หน้าจอ 01 และ 02 ใช้ left column สำหรับ primary narrative/diagnosis และ right column สำหรับ supporting collectors หรือ fixes หน้าจอ 05 ใช้สองคอลัมน์เท่ากันสำหรับ raw telemetry และ snapshots หน้าจอ 04 เปลี่ยนเป็น full-width table เพื่อ scan session history

Responsive behavior ไม่ได้ระบุเป็น frame หรือ breakpoint ใน Figma การ implement ภายหลังควรยึด responsive behavior ของ application baseline: collapse columns, allow horizontal table overflow, preserve keyboard order และไม่บีบข้อมูล telemetry จนอ่านผิด

## 4. Verified design tokens

ค่าต่อไปนี้อ่านจาก fills, strokes, text nodes และ layout properties ที่ใช้จริงใน top-level frames ไม่ใช่ค่าที่เดาจากภาพ

### Color tokens

| บทบาทที่เสนอ | ค่าที่ตรวจพบ |
| --- | --- |
| Main cream surface | `#F4F1EA`, `#FCF9F2`, `#F6F3EC` |
| Primary terracotta | `#8E2A1E` |
| Primary dark text | `#181715` |
| Secondary brown text | `#57423E`, `#8A716D` |
| Quiet border/fill | `#D5CEC6`, `#EBE8E1`, `#DCDAD3` |
| Success | `#D8F5DF`, `#00210B`, `#0F6D35` |
| Warning/gold | `#FFDC90`, `#3F2E00`, `#745B1C`, `#C2A35D` |
| Error | `#FFDAD6`, `#93000A`, `#BA1A1A` |
| Warning orange | `#FFDBCA`, `#331200`, `#9B4500` |

Figma ไม่มี local paint styles หรือ text styles ที่อ่านได้ และ local variables ที่อ่านได้เป็นศูนย์ ดังนั้นค่าข้างต้นเป็น observed node paints ไม่ใช่ shared Figma variables ปัจจุบัน M2.1B ควรสร้าง semantic CSS tokens ใน source โดยตั้งชื่อจากบทบาท ไม่ใช้ชื่อสีโดยตรง

### Typography

| บทบาทที่ตรวจพบ | Font และขนาด |
| --- | --- |
| Display/hero Thai | `Noto Serif Thai` SemiBold 22/30, SemiBold 28/36, Bold 40/48 |
| UI/body Thai | `IBM Plex Sans Thai` Regular 14/22 และ 16/26 |
| UI labels | `IBM Plex Sans Thai` Medium 12/16, SemiBold 14/20 และ 16/24 |
| Numeric/telemetry | `IBM Plex Mono` Medium 12/16 และ 14/20 |
| Additional observed text | `Loma` Regular 12/16 และหนึ่ง text node ที่ไม่มี font family |

`Loma` และ text node ที่ไม่มี family ต้องตรวจว่าตั้งใจใช้หรือเป็น fallback ก่อน implement หากไม่มี font packaging policy ให้ใช้ system fallback ที่รองรับ Thai และระบุความแตกต่างใน visual acceptance

### Radius, border และ effects

- Radius ที่ตรวจพบ: `0`, `4`, `12`, `9999`
- เส้นขอบที่ตรวจพบ: `#D5CEC6`, `#8A716D`, `#8E2A1E`, `#181715`, `#C2A35D`, `#BA1A1A`, `#0F6D35`
- `12 px` เหมาะกับ card/panel, `4 px` กับ compact controls, `9999 px` กับ badges/pills
- ไม่พบ effect styles หรือ shadow ที่ใช้เป็น shared style จากการอ่าน frames; ไม่ควรเพิ่ม shadow โดยไม่มีเหตุผลด้าน hierarchy

### States, icons และ visualizations

พบรูปแบบที่ควรทำเป็น reusable states: success badge, error badge, warning badge, numeric badge, outlined button, secondary button, inverted button, button with icon, empty snapshot placeholder และ table row status

Icons เป็น vector layers ขนาดทั่วไป 15–18 px และใช้ร่วมกับ label ใน tab/button ไม่มี asset package หรือ component library ที่ยืนยันได้จากไฟล์นี้ การ implement ควรใช้ icon set ที่มี license ชัดเจนหรือ inline SVG ที่สร้างจาก approved assets โดยไม่ดึง asset ภายนอกแบบไม่ตรวจสอบ

Charts ใน Figma เป็น static line/timeline illustrations สำหรับ future telemetry/diagnosis เท่านั้น ไม่ควรนำค่าตัวเลขในภาพ เช่น `86 FPS`, `89°C`, `24 ms` หรือ `84%` มาแสดงใน M2 เพราะเป็น sample content ไม่ใช่ live telemetry

## 5. Mapping กับ application ปัจจุบัน

| Figma frame/แนวคิด | Application screen | สถานะและขอบเขต |
| --- | --- | --- |
| 01 Live Monitor & Capture | Dashboard หลัง M3/M4/M5 | เป็น future live session screen; M2 ต้องใช้ shell/hero แบบ unavailable หรือ process discovery state โดยไม่แสดง live metrics |
| 02 Diagnosis Report | Sessions/report หลัง M6/M7 | Future diagnosis; ห้ามสร้าง verdict หรือ evidence ปลอมใน M2 |
| 03 Mod Inspector | Future Mod Inspector หลัง M7 | Deferred ตาม `PROJECT_DESIGN.md`; ไม่ implement ใน M2.1B |
| 04 Session History | Sessions หลัง M7 | ตารางและ before/after summary เป็น visual reference; M2 แสดง placeholder ที่ระบุ unavailable |
| 05 Advance Telemetry & Snapshots | Future telemetry detail หลัง M4/M5 | ใช้เป็น reference ของ metric cards/snapshot states; ยังไม่มี production collectors ใน M2 |

หน้าจอที่ specification ต้องมีแต่ Figma ยังไม่มี frame เฉพาะ:

- **Dashboard M2:** process discovery, candidates, manual selection, compatibility status
- **Game Library:** profile list, add/edit dialog, remove confirmation, persistence errors
- **Settings:** backend status, version, Auto Capture Off
- **Manual Process Selection:** searchable process list, identity revalidation, stale/error state
- **Game Profile Forms:** structured launch args, detection rules, validation
- **Compatibility Panels:** per-capability status and historical provenance

ข้อเสนอคือใช้ Figma header/card/badge language เป็น visual foundation แล้วเพิ่ม frames/state extensions สำหรับหน้าจอที่หายไป โดยไม่คัดลอก future telemetry content

## 6. Current application เทียบกับ Figma

ปัจจุบัน application ใช้ Vanilla TypeScript + Vite + Tauri 2 ตามที่อนุมัติแล้ว มี sidebar แนวตั้ง, routes `Dashboard`, `Game Library`, `Sessions`, `Settings`, surface tokens เดิม (`#f8f5ef`, `#efe8dc`, `#fffcf6`, `#8b3f2d`, `#79602c`), Segoe UI/Leelawadee UI/Tahoma และ Georgia display headings

Figma แตกต่างหลัก ๆ ดังนี้:

1. เปลี่ยนจาก sidebar เป็น horizontal top shell
2. ใช้ `Noto Serif Thai`, `IBM Plex Sans Thai`, `IBM Plex Mono`
3. ใช้ content split 7/5 หรือ 6/6 แทน panel stack แบบ M2 ปัจจุบัน
4. แสดง diagnostics, charts, collector cards และ session records ที่เป็น future functionality
5. ใช้ brand `LagLens` แทน product name ใน specification
6. ใช้ Mod/Deadlock-specific navigation ซึ่งขัดกับ game-agnostic MVP หากนำมาใช้ตรง ๆ

จึงควรทำ visual migration แยกจาก backend contract และคง M2 states ไว้เป็น first-class content ของ Dashboard/Game Library

## 7. Proposed component architecture สำหรับ Vanilla TypeScript

ไม่เสนอให้ย้ายไป React/Vue หรือเพิ่ม framework ใหม่ โครงสร้าง M2.1B ที่เสนอ:

- `AppShell`: header navigation, product identity, privacy badge, settings entry, skip link
- `NavTab`: active/inactive/keyboard focus state, `aria-current`
- `Button`: primary, outlined, secondary, inverted, icon button, disabled/loading
- `StatusBadge`: available/limited/unavailable/not-tested, success/warning/error/numeric
- `Panel` และ `SectionHeader`: common padding, border, radius, action slot
- `ProcessCandidateCard` / `ProcessTable`: confidence, evidence, PID, creation time, path availability
- `ProfileList` / `ProfileRow`: optional library, view/edit/remove actions
- `ProfileFormDialog`: structured arguments and detection rules with inline errors
- `CompatibilityPanel` / `CapabilityRow`: status, reason, provider, test environment, historical label
- `EmptyState`, `LoadingState`, `ErrorState`, `PartialDataState`, `NotImplementedState`
- Future-only `MetricCard`, `CollectorCard`, `SnapshotCard`, `EvidenceTimeline`, `VerdictCard` — define visual contracts only when their milestone starts

Render functions should consume typed data from `src/services/m2.ts`; no component may invent telemetry or duplicate Rust validation. CSS should define tokens and primitives; TypeScript should own state transitions and DOM event wiring.

## 8. Required frontend changes in M2.1B

แผนนี้ยังไม่ implement แต่ระบุ scope ที่ต้องเปลี่ยน:

1. เพิ่ม semantic CSS token layer จาก observed Figma colors, typography, radii, borders และ spacing
2. เปลี่ยน shell เป็น top header โดยรักษา product name `อย่าพึ่งโดนเน็ต` และ privacy wording ที่สอดคล้อง safety rules
3. จัด Dashboard M2 เป็น discovery-first state: candidates, manual process list, compatibility panel และ disabled monitoring action
4. จัด Game Library เป็น profile list + dialog ที่อ่านง่ายบน 720 px minimum width
5. ทำ Sessions และ Settings เป็น honest unavailable/placeholder states จนกว่า milestone ที่เกี่ยวข้องจะเสร็จ
6. เพิ่ม explicit responsive rules สำหรับ 1280 design baseline, narrow desktop และ keyboard focus
7. ปรับ Thai typography พร้อม fallback ที่ตรวจสอบได้; ไม่ bundle font โดยไม่ได้รับอนุมัติ licensing
8. รักษา Tauri IPC commands, capability manifest และ Rust business logic เดิมทั้งหมด

## 9. Functionality preservation strategy

M2.1B ต้องคง behavior ต่อไปนี้แบบ regression-tested:

- `list_running_processes` และ `discover_game_processes`
- PID + creation time revalidation ใน `validate_process_identity`
- confidence/evidence และ Java ambiguity
- manual selection โดยไม่มี profile
- Game Library CRUD และ schema-versioned local JSON persistence
- structured `{code, message}` errors
- per-capability compatibility statuses, provider และ historical evidence
- bundled local `main` WebView capability restrictions
- Auto Capture default Off
- Start Monitoring และ actual launch unavailable จนกว่า M3

Figma sample metrics, Deadlock labels, PresentMon live status, network values และ diagnosis findings ต้องถูกแทนด้วย null/empty/unavailable states ใน M2 ไม่ใช่ hardcoded demo values

ข้อจำกัด technical debt ที่ต้องคงไว้ในแผน: millisecond process identity (เสนอ FILETIME เต็มความละเอียดสำหรับ M3), profile-dependent candidate detection, unresolved launcher URI policy, automated UI testing unavailable, และข้อจำกัด PresentMon/NVIDIA/AMD/Intel/network จาก M1.1

## 10. Proposed design system

### Semantic CSS tokens

```css
:root {
  --color-surface: #f4f1ea;
  --color-panel: #fcf9f2;
  --color-text: #181715;
  --color-text-muted: #57423e;
  --color-border: #d5cec6;
  --color-primary: #8e2a1e;
  --color-success: #0f6d35;
  --color-warning: #745b1c;
  --color-danger: #ba1a1a;
  --radius-control: 4px;
  --radius-panel: 12px;
  --radius-pill: 9999px;
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 24px;
  --space-6: 32px;
}
```

สีในตัวอย่างข้างต้นเป็น verified Figma values; semantic names และ spacing token names เป็น implementation proposal เพราะ Figma ไม่ได้เปิด shared variables ให้ตรวจพบ

### Accessibility requirements

- ใช้ semantic `header`, `nav`, `main`, `section`, `dialog`, `table`, `dl`
- `aria-current` สำหรับ active navigation และ `role=status` สำหรับ loading/selection state
- focus ring ที่เห็นชัดบน cream และ terracotta surfaces
- keyboard order ต้องสอดคล้องกับ visual order; dialog ต้องมี focus entry/return
- อย่าใช้สีเพียงอย่างเดียวแยก success/warning/error
- ตัวเลข telemetry ในอนาคตต้องมีหน่วย, provenance และ missing reason
- Thai text ต้องรองรับการ wrap และไม่ตัดคำสำคัญใน card/table

## 11. Missing และ ambiguous requirements

ต้องตัดสินใจก่อนหรือระหว่าง M2.1B:

1. Product name ต้องคง `อย่าพึ่งโดนเน็ต` ตาม specification หรือจะอนุมัติให้ใช้ `LagLens` เป็น brand ใหม่
2. Navigation จะเปลี่ยนจาก 4 routes ปัจจุบันเป็น 5 Figma tabs หรือ map Figma tabs เข้ากับ routes เดิมอย่างไร
3. Dashboard M2 จะใช้ top shell เต็มรูปแบบหรือรักษา sidebar จนกว่าจะมี live monitoring
4. Font policy สำหรับ `Noto Serif Thai`, `IBM Plex Sans Thai`, `IBM Plex Mono` และ fallback/license
5. M2 compatibility panel จะวางใน Dashboard, Settings หรือทั้งสองแห่ง
6. Empty/loading/error visual variants ยังไม่มี frame แยกใน Figma
7. Figma sample data เป็น illustrative เท่านั้น ต้องกำหนด copy สำหรับ unavailable/historical states
8. Responsive behavior ต่ำกว่า 1280×1024 ยังไม่มี design specification

ข้อเสนอเริ่มต้น: คง product name และ routes เดิม, ใช้ Figma top-shell visual language, เพิ่ม M2-specific frames/states ใน implementation plan และไม่เปลี่ยน backend contract

## 12. Pre-redesign acceptance requirements

ก่อนเริ่ม M2.1B ควรมี:

- M2 acceptance matrix ที่ยังคง user-reported PASS และ PARTIAL/NOT TESTED/BLOCKED ตามหลักฐานจริง
- Manual UI checks ที่จำเป็นสำหรับ M2-04, M2-05, M2-06, M2-10, M2-11, M2-12, M2-13, M2-14 และ M2-15 หรือยืนยัน waiver ที่ชัดเจน
- Profile persistence และ Minecraft profile ไม่เสียหาย
- ไม่มี source change จาก M2.1A
- Baseline screenshot ของ current app ถ้าต้องการ visual diff ภายหลัง
- Git working tree inventory และ checkpoint ที่ไม่รวม user profile/logs/credentials

M2-05 ต้องเปิด Minecraft Java ใน local world และตรวจ `javaw.exe` พร้อม window evidence ด้วยตนเอง เพราะ automated UI tooling ยังใช้ไม่ได้ M2-14 ต้องใช้ keyboard จริงหรือ automation ที่ติดตั้งและอนุมัติแล้ว

## 13. Safe Git checkpoint

ตอนนี้ไม่มี commit ใหม่และไม่มีการ reset/clean/discard การเปลี่ยนแปลงเดิม M2.1A เพิ่มเฉพาะเอกสารแผนนี้

ก่อน implementation:

1. ตรวจ `git status --short` และ `git diff` ของ baseline
2. แยก source/docs ที่ตั้งใจเก็บจาก `profiles.json`, logs, screenshots และ user data
3. สร้าง checkpoint commit เฉพาะเมื่อผู้ใช้อนุมัติอย่างชัดเจน
4. หลัง checkpoint ให้ทำ M2.1B ในชุดการเปลี่ยนแปลงที่ review แยกได้

ห้ามใช้ `git reset --hard`, `git clean`, `git checkout` หรือ overwrite existing changes

## 14. Proposed redesign implementation sequence

M2.1B ที่เสนอ:

1. Confirm open decisions และ baseline acceptance evidence
2. เพิ่ม CSS tokens, typography fallback และ layout primitives โดยยังไม่เปลี่ยน IPC
3. เปลี่ยน AppShell/header/navigation และตรวจ keyboard/focus
4. ย้าย Dashboard M2 ไป discovery-first composition พร้อม compatibility/historical states
5. ย้าย Game Library list/dialog/error/empty states
6. ปรับ Sessions/Settings เป็น honest placeholders และคง M3 disabled states
7. ตรวจ responsive behavior ที่ 1280, 1024 และ narrow desktop
8. ทำ visual regression screenshots เท่าที่ tooling รองรับ และ manual keyboard/accessibility pass
9. รัน lint, typecheck, build, Rust tests, Tauri build และ M2 acceptance regression
10. รายงาน visual diff, known limitations และรอ acceptance ก่อน milestone ถัดไป

ไม่รวม live monitoring, launcher, telemetry collectors, diagnosis engine, Mod Inspector behavior หรือ Figma file mutation

## 15. Regression และ visual acceptance strategy

Automated regression:

- รัน Rust tests เดิม 12 รายการและ IPC security tests
- รัน frontend lint/typecheck/build
- ตรวจว่า IPC command names และ capability manifest ไม่เปลี่ยน
- ตรวจ no-fabricated-data rule ผ่าน source review
- เพิ่ม DOM-level tests เฉพาะเมื่อมี approved lightweight harness; ห้ามอ้างเป็น real Tauri E2E

Manual visual acceptance:

- shell/header spacing และ active navigation
- typography Thai/English/numeric
- candidate confidence/evidence readability
- Game Library CRUD และ dialog focus
- compatibility status provenance
- loading/empty/error/disabled states
- resize และ keyboard traversal
- screenshot comparison กับ Figma frames โดยไม่นำ future metrics มาเป็น live data

## 16. Visual acceptance criteria

M2.1B จะถือว่าผ่านเมื่อ:

- ใช้ visual language จาก Figma โดยไม่ขัด product/security invariants
- product name และ game-agnostic behavior ถูกต้อง
- ทุก M2 IPC behavior เดิมยังทำงาน
- ไม่มี sample FPS/CPU/RAM/GPU/network/diagnosis ถูกแสดงเป็นค่าจริง
- historical M1.1 findings มี label และ provenance
- keyboard focus, semantic structure และ responsive layout ตรวจได้
- disabled M3 actions ยังสื่อสารว่า not implemented
- screenshots หรือ manual review ยืนยัน hierarchy, spacing, tokens และ states

## 17. Risks และ blockers

- Figma เป็น design direction ที่เน้น future monitoring/diagnosis แต่ M2 backend ยังไม่มี telemetry session
- Product brand `LagLens` ขัด product name ใน specification
- Figma ไม่มี Dashboard/Game Library/Settings/empty/error frames โดยตรง
- ไม่มี shared Figma components/variables/styles ที่ตรวจพบ ต้องสร้าง CSS token layer ใน code โดยอิง observed values
- PresentMon/ETW ถูกแสดงเป็น live collector ใน Figma แต่ M1.1 ระบุ No-Go ใน tested ordinary-user token
- Mod Inspector และ Deadlock-specific content ขัด game-agnostic MVP และยังอยู่นอก M2.1B
- Automated UI tooling ยัง unavailable; visual acceptance ต้องพึ่ง manual หรือเพิ่มเครื่องมือที่ได้รับอนุมัติ
- Thai font availability/licensing และ responsive behavior ยังไม่ถูกระบุครบ

## 18. Proposed updates to PROJECT_DESIGN.md

ยังไม่แก้ `PROJECT_DESIGN.md` ใน M2.1A เพื่อไม่ overwrite approved specification ข้อเสนอสำหรับการแก้ใน M2.1B:

1. เพิ่ม Figma-derived shell option: 67 px top header, 24 px workspace padding, 24 px section gap และ 7/5, 6/6 layout primitives
2. เพิ่ม semantic token table ที่ระบุ verified values และ fallback policy
3. เพิ่ม explicit M2 Dashboard discovery-first composition และ compatibility provenance
4. ระบุ Figma frames 01–05 เป็น future milestone references ไม่ใช่ M2 live functionality
5. เพิ่ม states สำหรับ loading, empty, partial metadata, ambiguous, validation error, persistence error และ not implemented
6. ระบุ product name `อย่าพึ่งโดนเน็ต` เป็น invariant แม้ reference design ใช้ `LagLens`

## 19. Proposed M2.1B scope

M2.1B ควรเป็น implementation ของ visual shell และ M2 screens เท่านั้น: CSS tokens, top-shell/navigation, Dashboard discovery-first, Game Library, Compatibility panel, honest Sessions/Settings placeholders, accessibility/responsive behavior และ regression checks

M2.1B ไม่ควรแก้ Rust modules, IPC contracts, process identity precision, launcher URI policy, telemetry providers, session manager หรือ Figma source file

**M2.1A จบที่ analysis/planning และรอ explicit approval ก่อนเริ่ม M2.1B**
