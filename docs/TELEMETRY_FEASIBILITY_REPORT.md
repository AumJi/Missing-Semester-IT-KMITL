# รายงานความเป็นไปได้ของ Telemetry — M1.1

ทดสอบวันที่ 3 ธันวาคม 2026 สำหรับ **อย่าพึ่งโดนเน็ต** บน Windows 11 x64 ผลนี้ใช้กับเครื่อง ไดรเวอร์ และสิทธิ์ที่ระบุด้านล่าง โค้ดทดลองอยู่ใน [`experiments/m1-1/`](../experiments/m1-1/) และไม่เชื่อมกับแอป Tauri ข้อมูลดิบอยู่ใน `artifacts/m1-1/` ซึ่ง Git ไม่ติดตาม

## ข้อสรุปสำหรับการนำไปใช้

| Collector | สถานะที่วัดได้ | ข้อเสนอ |
| --- | --- | --- |
| CPU และ RAM ระดับเครื่อง | Available | **Go** ใช้ `GetSystemTimes` และ `GlobalMemoryStatusEx` เป็นแหล่งหลักบน Windows |
| CPU และ RAM ระดับโปรเซส | Available สำหรับสองเป้าหมายที่ทดสอบ | **Go** ใช้ `GetProcessTimes` และ `GetProcessMemoryInfo` ด้วย `PROCESS_QUERY_LIMITED_INFORMATION` และยืนยัน PID พร้อมเวลาเริ่มโปรเซส |
| Frame capture ผ่าน PresentMon/ETW | Unavailable บนบัญชีและเครื่องที่ทดสอบ | **No-Go** สำหรับการเปิด capture เป็นค่าปริยายในสภาพแวดล้อมนี้ พิจารณา **Conditional Go** เมื่อทดสอบผ่านบนสภาพแวดล้อมที่ Windows อนุญาตให้ trace อยู่แล้ว |
| GPU adapter inventory ผ่าน DXGI | Available | **Go** ใช้ DXGI LUID แยก adapter ในการ enumerate ครั้งเดียว เก็บ vendor/device ID และสถานะ software adapter แยกกัน |
| Windows PDH | Available บนเดสก์ท็อปปกติและ Unavailable ใน sandbox ที่ทดสอบ | **Conditional Go** ใช้ `PdhAddEnglishCounterW` เป็นแหล่งเสริม เริ่มจากค่า per-engine และ per-adapter ที่ยืนยันการจับคู่แล้ว |
| NVIDIA NVML | Available สำหรับ utilization, VRAM, อุณหภูมิ และ clock บน RTX 4060 Laptop; power มีค่าผิดปกติ | **Conditional Go** เปิดแยกตาม metric และยืนยันความสมเหตุสมผลของ power ก่อนใช้วินิจฉัย |
| AMD ADLX | อ่าน utilization, อุณหภูมิ และ VRAM บน Radeon 780M ได้ในเดสก์ท็อป; sandbox ไม่รองรับ VRAM และการปิดหลังอ่าน metrics มีปัญหา | **Conditional Go** สำหรับทดสอบเพิ่มใน M4 ใช้ DXGI/PDH เป็นทางเลือกจนกว่าจะยืนยัน ownership และ shutdown ซ้ำได้ |
| Intel IGCL | Not Tested | **Conditional Go** สำหรับประเมินต่อเมื่อมีฮาร์ดแวร์ตรงรุ่น ใช้ DXGI และ PDH ที่ตรวจแล้วเป็นทางเลือกเบื้องต้น |
| Network | Not Tested ใน M1.1 | รอทดสอบใน M5 ก่อนประเมิน Go / No-Go |

## สภาพแวดล้อม

- Windows x64 build `26300`, interactive session `1`, `Administrator=False`, `PerformanceLogUsers=False` สำหรับการทดสอบเดสก์ท็อป ไม่มีการเปลี่ยนสมาชิกกลุ่ม สิทธิ์ หรือการตั้งค่า Windows
- AMD Ryzen 7 8845HS พร้อม Radeon 780M, logical processors 16 ตัว, RAM ที่ Windows รายงาน `33,617,727,488` bytes หรือประมาณ 31.31 GiB
- DXGI พบ NVIDIA GeForce RTX 4060 Laptop GPU (`10DE:28A0`, LUID low `92333`), รายการ Radeon 780M ชื่อเดียวกันสองรายการ (`1002:1900`, LUID low `87556` และ `133853`) และ Microsoft Basic Render Driver ที่ระบุว่าเป็น software adapter หนึ่งรายการ ชื่อและ vendor/device ID อย่างเดียวแยกสองรายการ AMD นี้ไม่ได้
- NVIDIA driver `621.40`, WDDM ตาม `nvidia-smi`; Windows AMD ADLX runtime `1.1.0.56` มีลายเซ็น Windows Hardware Compatibility Publisher ที่ตรวจสอบผ่าน ใช้ AMD SDK `v1.1` จาก archive ทางการ SHA-256 ที่บันทึกไว้คือ `5cd94a699165bcfc8fe272dfbab12b6f90b1e317ab8c27bc05be6ad012019894`
- PresentMon console x64 `v2.3.1` จาก release ทางการ ลายเซ็น Intel Corporation ตรวจสอบผ่าน SHA-256 ตรงกับ GitHub `364e5d98d4d134bd54dd25c22ed2ca2f4883f8bc3ed6502bee0c151e3436d30c` ตัวเลือก `--restart_as_admin` ไม่ได้ใช้ [PresentMon release](https://github.com/GameTechDev/PresentMon/releases/tag/v2.3.1) · [ตัวเลือก console รุ่นที่ใช้](https://raw.githubusercontent.com/GameTechDev/PresentMon/v2.3.1/README-ConsoleApplication.md)
- Visual Studio Build Tools `18.12.1`, MSVC `14.52.37025`, Windows SDK `10.0.26100.0` โค้ดโพรบและ workload คอมไพล์ x64 ด้วย C++20, `/W4 /WX /O2`

## คำสั่งและวิธีทดสอบ

คำสั่ง build แบบเต็มอยู่ใน [คู่มือโพรบ](../experiments/m1-1/README.md) คำสั่งต่อไปนี้รันจากราก repository โดยโหมด Direct3D และ Benchmark เปิดหน้าต่าง workload ของโพรบเอง ส่วน Minecraft เลือกหน้าต่าง Java ที่ผู้ใช้เปิดเอง

```powershell
.\experiments\m1-1\Run-Probes.ps1 -Mode Direct3D
.\experiments\m1-1\Run-Probes.ps1 -Mode Inventory
.\experiments\m1-1\Run-Probes.ps1 -Mode Benchmark
.\experiments\m1-1\Run-Probes.ps1 -Mode Minecraft
.\experiments\m1-1\Summarize-Probes.ps1
.\artifacts\m1-1\telemetry_probe.exe reliability
.\artifacts\m1-1\adlx_probe.exe init-only
.\artifacts\m1-1\adlx_probe.exe
```

ตัวรัน PresentMon ใช้ PID ที่เลือก ระยะเวลา 10 วินาที และชื่อ trace เฉพาะรอบ `--process_id <pid> --timed 10 --terminate_after_timed --no_console_stats --qpc_time --output_file <csv> --session_name MissingSemester-M11-<target>` โพรบ Windows เก็บข้อมูลพร้อมกัน 6 ตัวอย่างที่ประมาณ 1 Hz โดยมี `ts_ms` แบบ UTC Unix epoch milliseconds

## Frame capture และ process attribution

| เป้าหมาย | ผล PresentMon | หลักฐานแยกจาก PresentMon |
| --- | --- | --- |
| Direct3D 11 แบบ windowed, PID `45032` | Exit `6`, `failed to start trace session: access denied`, ไม่มี CSV | C++ workload บันทึก `Present()` สำเร็จ 720 ครั้ง และโพรบ system/process บันทึก 6 ตัวอย่าง |
| Minecraft Java `26.3`, PID `45260` | Exit `6`, ข้อความ ETW access denied เดียวกัน, ไม่มี CSV | พบหน้าต่างของโปรเซส Java ใน session เดสก์ท็อป และยืนยันเวลาเริ่มโปรเซสตรงกันตลอด 6 ตัวอย่าง CPU/RAM |

การเรียก `StartTraceW` ด้วยชื่อเฉพาะของ PoC และไม่มีการ enable provider คืน `ERROR_ACCESS_DENIED` (`5`) โพรบจึงไม่มี trace handle ที่ต้องหยุด ตามเอกสาร Microsoft การควบคุม ETW session ต้องขึ้นกับบัญชี กลุ่ม หรือ service ที่มีสิทธิ์ ผลนี้ยืนยันว่าเส้นทาง console ใช้ไม่ได้ภายใต้ token นี้ และยังไม่บอกผลของแต่ละ graphics API หากเครื่องอื่นเปิด capture ได้ [Microsoft StartTraceW](https://learn.microsoft.com/en-us/windows/win32/api/evntrace/nf-evntrace-starttracew)

Direct3D ใช้ QPC ก่อนและหลัง `Present()` เทียบกับ `GetSystemTimePreciseAsFileTime` ความถี่ QPC `10,000,000 Hz` เวลาของ 719 ช่วงเรียงเพิ่มขึ้นทั้งหมด และผลต่างสูงสุดระหว่างเวลา elapsed จาก QPC กับ UTC แบบมิลลิวินาทีคือ `0.508 ms` ในรอบนี้ ตัดช่วงเปลี่ยน cadence หนึ่งช่วงออกจากการคำนวณ phase

| cadence เป้าหมาย | ช่วงที่วัดได้ | มัธยฐานช่วง `Present()` | P95 |
| --- | ---: | ---: | ---: |
| 16.667 ms | 479 | 15.539 ms | 30.744 ms |
| 33.333 ms | 239 | 31.266 ms | 46.593 ms |

การอ้างอิงนี้วัดจังหวะที่แอปเรียก `Present()` ค่า pacing จึงขึ้นกับการจัดตารางของ Windows ด้วย การไม่มีแถว PresentMon ทำให้ยังยืนยัน PID และ swap chain จาก trace, ความถูกต้องของ frame timestamps, capture coverage, dropped/displayed frames และความคลาดเคลื่อนเทียบกับข้อมูลอ้างอิงไม่ได้ [Microsoft QPC](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps) · [PresentMon console metrics](https://raw.githubusercontent.com/GameTechDev/PresentMon/v2.3.1/README-ConsoleApplication.md)

Minecraft รุ่นที่ทดสอบรองรับทั้ง OpenGL และ Vulkan ข้อมูลที่เก็บยืนยัน PID และเวอร์ชันจากหน้าต่างเกม โดยยังไม่มีการยืนยัน backend ที่เกมเลือกสำหรับรอบนั้น จึงให้สถานะ **Not Tested** สำหรับความถูกต้องของ OpenGL frame stream โดยเฉพาะ การตรวจครั้งถัดไปควรใช้ backend ที่เกมแสดงในหน้าจอ F3 `system_specs` เป็นหลักฐานประกอบ [Minecraft Java 26.3](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-3) · [Mojang อธิบายวิธีดู backend ใน F3](https://www.minecraft.net/en-us/article/minecraft-java-edition-26-2)

## CPU, RAM และ Windows Performance Counters

- `GetSystemTimes` และ `GlobalMemoryStatusEx` คืนค่าในโพรบ desktop; `GetProcessTimes` และ `GetProcessMemoryInfo` คืนค่าบน D3D11 และ Minecraft โดยใช้สิทธิ์ query เท่านั้น ค่า working set / private bytes ตัวอย่างสุดท้ายคือ Direct3D `49.47 / 34.06 MiB` และ Minecraft `1527.36 / 2924.15 MiB` ในรอบนั้น ใช้ผลต่าง user + kernel CPU เวลา 100 ns; kernel time ระดับเครื่องรวม idle อยู่ด้วย [GetSystemTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes) · [GetProcessMemoryInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo)
- `telemetry_probe.exe sample 4294967295 1` ทดสอบ PID ที่ใช้ไม่ได้ ได้ `process:null` และ Win32 `87` ตัวอย่าง CPU/RAM ระดับเครื่องในแถวเดียวกันยังมีค่า
- บนเดสก์ท็อป `typeperf.exe -q "GPU Engine"` exit `0`; `Get-Counter -ListSet 'GPU Engine'` พบชุด counter; `Get-Counter '\Processor(_Total)\% Processor Time'` คืนประมาณ `18.06%` ในตัวอย่างที่ทดสอบ `PdhAddEnglishCounterW` เปิด query, เพิ่ม counter, เก็บสองตัวอย่างห่างประมาณ 1.05 วินาที และ format สำเร็จทั้งสี่ชุด รายการที่อ่านได้คือ CPU `1`, GPU Engine `742`, GPU Adapter Memory `3` และ GPU Process Memory `68` จำนวนเหล่านี้วัดการเข้าถึง counter instances ในรอบนั้น การระบุ GPU utilization ของเกมยังต้องทดสอบ mapping, counter lifetime และ aggregation [PdhAddEnglishCounterW](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw) · [GPU ใน Task Manager](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/)
- การทดสอบซ้ำภายใน sandbox ได้ `typeperf=-1073738824`, `Get-Counter GPU Engine=c0000bc8` และ `Get-Counter Processor=c0000bb8` ตรงกับอาการเดิม การทดสอบด้วย token เดสก์ท็อปปกติพบ counter โดยไม่มีการแก้สิทธิ์ สาเหตุภายใน sandbox ที่เจาะจงยังไม่ได้ยืนยัน

## ความเข้ากันได้แยกตาม GPU provider

| Provider | การทดสอบฮาร์ดแวร์ | ข้อจำกัดและทางเลือก |
| --- | --- | --- |
| DXGI | อ่าน Radeon 780M, RTX 4060 Laptop และ software adapter ได้ | `DedicatedVideoMemory` คือขนาดความจุ ควรใช้ PDH หรือ vendor telemetry เมื่อจำเป็นต้องอ่านการใช้งานจริง การจับคู่ AMD สอง LUID ต้องยืนยันเพิ่ม [Microsoft DXGI enumeration](https://learn.microsoft.com/en-us/windows/win32/direct3d11/overviews-direct3d-11-devices-enum) |
| Windows GPU counters | PDH คืน GPU Engine, GPU Adapter Memory และ GPU Process Memory instances บน desktop | ทดสอบชื่อ counter, LUID/PID, อายุ instance และวิธีรวม per-engine ก่อนแสดงค่าเกม หาก PDH ใช้ไม่ได้ ให้คง DXGI identity และ metric จาก vendor ที่อ่านได้ |
| NVIDIA NVML | โหลด `System32\nvml.dll` และเรียก NVML โดยตรงสำเร็จ RTX 4060 Laptop คืน utilization, VRAM, อุณหภูมิ, clock และ power เทียบอาการกับ `nvidia-smi.exe` ซึ่งใช้ backend เดียวกัน | พบ power `588.206 W` ทั้งตอน inventory และตัวอย่างแรกของ benchmark รอบหนึ่ง ขณะที่ 25 จาก 26 ตัวอย่าง benchmark อยู่ช่วง `2.250–4.238 W` และ `nvidia-smi` รายงาน power limit สูงสุด `85 W` ทำเครื่องหมาย power เป็น Limited จนตรวจสอบความสมเหตุสมผลและช่วงเริ่มต้นของไดรเวอร์ได้ [NVIDIA NVML](https://docs.nvidia.com/deploy/nvml-api/latest/nvml-api-reference.html) |
| AMD ADLX | SDK `v1.1` อ่าน AMD Radeon 780M ได้หนึ่งรายการ ใน sandbox ตัวอย่างให้ GPU `7%`, `50 °C` และ VRAM `null` พร้อม unsupported flag บนเดสก์ท็อปตัวอย่างให้ GPU `29%`, `52 °C` และ dedicated VRAM `382 MB` ตามหน่วย SDK | `init-only` ปิดได้ status `0`; หลังอ่าน metrics ปิดด้วย `ADLX_ORPHAN_OBJECTS` (`11`) และโพรบ exit `3` ทั้งใน sandbox และเดสก์ท็อป การใช้งาน production ต้องยืนยัน ownership และ shutdown ซ้ำ ให้ใช้ DXGI และ PDH ที่ตรวจแล้วเป็นทางเลือก [AMD ADLX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX/tree/v1.1) |
| Intel IGCL | **Not Tested** ไม่มี Intel GPU ใน DXGI inventory ข้อมูลความเป็นไปได้มาจากเอกสาร | ใช้ runtime จากไดรเวอร์ Intel ตามเอกสาร API telemetry ต้องใช้แอป 64 บิตตามข้อจำกัด Level Zero ที่ระบุใน SDK ทดสอบไดรเวอร์ ฮาร์ดแวร์ และสิทธิ์ก่อนเปิดใช้ [Intel IGCL](https://github.com/intel/drivers.gpu.control-library) |

NVML, ADLX และ IGCL เป็นตัวเลือก read-only แยกกัน การเลือก binding/headers และเงื่อนไขแจกจ่าย artifact ต้องทบทวนก่อนบรรจุใน installer การทดสอบนี้ใช้ runtime ของไดรเวอร์ที่มีอยู่แล้ว

## Collector reliability

- `telemetry_probe.exe reliability` ตรวจการเริ่ม worker ปกติ, startup failure ที่จับได้และส่ง value `null`, worker ที่รอจนถึง timeout ตั้งไว้ `120 ms`, cancellation แบบร่วมมือ และ worker ปกติที่ยังบันทึกตัวอย่างต่อหลังทั้งสองเหตุการณ์ รอบสุดท้ายได้ timeout และ join ภายใน `123 ms`, healthy samples `7`, exit `0` คิวทดลองถูกจำกัดที่ 4 รายการและเก็บ 4 ค่าล่าสุด โดยนับการทิ้งค่าเก่าได้ 3 รายการ
- ในเหตุการณ์จริง PresentMon exit `6` ทั้งสองรอบ โพรบ system/process อิสระยังจบ exit `0` และบันทึก 6 ตัวอย่างต่อรอบ Git ไม่ติดตาม stdout/stderr และข้อมูล PID ที่บันทึกไว้ใน `artifacts/m1-1/`
- ผลครอบคลุมการผิดพลาดระดับ subprocess และการยกเลิก worker ที่ร่วมมือใน PoC การ crash ใน native DLL, การหยุด I/O ที่ไม่ยอมคืน, และการ flush ข้อมูล session ของแอปต้องทดสอบระหว่าง integration

## Performance benchmark

ใช้ D3D11 workload แบบเดิม 19 วินาทีต่อรอบ โดยเริ่มเก็บหลัง warm-up 3 วินาที ลำดับ `baseline → monitoring → monitoring → baseline` ระยะเก็บแต่ละรอบประมาณ 12 วินาที Baseline อ่าน system/process ต้นและท้ายช่วง ส่วน monitoring มี 13 ตัวอย่างที่ประมาณ 1 Hz พร้อม NVML และเขียนผลลง JSONL วัด CPU จากผลต่าง `GetSystemTimes` และ `GetProcessTimes` คิด CPU ของแต่ละโปรเซสเป็นสัดส่วนของเวลาที่ผ่านไปคูณ logical processors 16 ตัว RAM ของโพรบใช้ peak working set และ RAM เครื่องใช้ค่าเฉลี่ย `total - available` จากตัวอย่างที่มี

| รอบ | ช่วงวัด | CPU เครื่อง | CPU workload | CPU โพรบ | Peak RAM โพรบ | RAM เครื่องใช้เฉลี่ย |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Baseline 1 | 12.080 s | 16.787% | 0.178% | 0.024% | 6.75 MiB | 24,489.1 MiB |
| Monitoring 1 | 12.002 s | 11.635% | 0.081% | 0.024% | 30.83 MiB | 24,401.5 MiB |
| Monitoring 2 | 12.003 s | 16.119% | 0.187% | 0.041% | 30.83 MiB | 24,496.9 MiB |
| Baseline 2 | 12.034 s | 13.404% | 0.024% | 0.016% | 6.75 MiB | 24,488.4 MiB |

ค่าเฉลี่ย CPU ของโพรบขณะ monitoring คือ **0.033% ของ CPU ทั้งเครื่อง** เทียบกับเป้าประมาณ **3%** ค่า peak working set สูงสุด **30.83 MiB** ผลต่าง CPU เครื่องระหว่างกลุ่มรอบประมาณ −1.22 จุดเปอร์เซ็นต์และมีความผันผวนระหว่างรอบ จึงใช้ค่า CPU ของโปรเซสโพรบเป็นหลัก ขอบเขตที่วัดคือ Win32 system/process + NVML + การเขียน JSONL ในช่วงสั้น งบของแอปเต็มยังต้องวัดใหม่เมื่อรวม WebView, frame capture, persistence และ collectors อื่น โดยทำหลายรอบต่อ workload และรวม subprocess ที่ใช้งานจริง

## ประเด็นที่ต้องทดสอบก่อนใช้งานจริง

1. **ETW และ coverage** ยืนยันอย่างน้อยหนึ่งเกมภายใต้นโยบายสิทธิ์ที่อนุมัติไว้แล้ว ก่อนเลือก provider ใน M5 หากเข้า trace ไม่ได้ให้แสดง `null` พร้อมเหตุผลและเก็บ CPU/RAM/GPU ต่อ ห้ามสร้าง FPS จาก GPU load
2. **Attribution** ใช้ PID พร้อม creation time, LUID และข้อมูลจาก provider ที่ยืนยันได้ ทดสอบ PID reuse, hybrid GPU และการเปลี่ยน swap chain ก่อนสรุป metric ของเกม
3. **Sensor integrity** ตรวจ power ของ NVIDIA เทียบกับช่วงที่ไดรเวอร์รองรับและยืนยัน ADLX shutdown อย่าเปรียบเทียบ capacity จาก DXGI กับ usage จากผู้ผลิตโดยตรง
4. **Benchmark เต็มระบบ** วัด app + WebView + helper และเปรียบเทียบภายใต้ workload เดิมในรอบยาวขึ้น ผลขณะนี้รองรับงบของ PoC เฉพาะส่วนที่วัด

การเริ่ม M2 ต้องได้รับอนุมัติแยกหลัง M1.1
