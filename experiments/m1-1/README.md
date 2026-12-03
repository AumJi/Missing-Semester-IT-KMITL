# โพรบ Telemetry แบบแยกจากแอป — M1.1

รันจากราก repository บน Windows x64 โพรบนี้ไม่ถูกเรียกจาก Rust/Tauri และไฟล์ใน `artifacts/m1-1/` ไม่อยู่ใน Git อ่านผลและข้อจำกัดใน [รายงาน M1.1](../../docs/TELEMETRY_FEASIBILITY_REPORT.md)

## การเตรียมเครื่องและ build

สร้าง `artifacts\m1-1` แล้วใช้ x64 Developer Command Prompt ของ Visual Studio Build Tools จากราก repository

```cmd
cl /nologo /std:c++20 /EHsc /W4 /WX /O2 /Foartifacts\m1-1\telemetry_probe.obj /Feartifacts\m1-1\telemetry_probe.exe experiments\m1-1\telemetry_probe.cpp /link dxgi.lib pdh.lib psapi.lib advapi32.lib
cl /nologo /std:c++20 /EHsc /W4 /WX /O2 /Foartifacts\m1-1\d3d_workload.obj /Feartifacts\m1-1\d3d_workload.exe experiments\m1-1\d3d_workload.cpp /link d3d11.lib dxgi.lib user32.lib
```

สำหรับ ADLX ให้แตก archive ของ [AMD ADLX SDK `v1.1`](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX/tree/v1.1) ลง `artifacts\m1-1\amd-sdk\ADLX-1.1` โพรบใช้ helper จาก archive และ runtime AMD ของไดรเวอร์ที่ติดตั้งอยู่

```cmd
cl /nologo /std:c++20 /EHsc /W4 /WX /O2 /DUNICODE /D_UNICODE /Iartifacts\m1-1\amd-sdk\ADLX-1.1 /Foartifacts\m1-1\ /Feartifacts\m1-1\adlx_probe.exe experiments\m1-1\adlx_probe.cpp artifacts\m1-1\amd-sdk\ADLX-1.1\SDK\ADLXHelper\Windows\Cpp\ADLXHelper.cpp artifacts\m1-1\amd-sdk\ADLX-1.1\SDK\Platform\Windows\WinAPIs.cpp
```

สำหรับ frame capture ให้วาง `PresentMon-2.3.1-x64.exe` จาก [release ทางการ](https://github.com/GameTechDev/PresentMon/releases/tag/v2.3.1) ใน `artifacts\m1-1` ตรวจ `Get-FileHash -Algorithm SHA256` เทียบกับ asset digest `364e5d98d4d134bd54dd25c22ed2ca2f4883f8bc3ed6502bee0c151e3436d30c` และตรวจลายเซ็นด้วย `Get-AuthenticodeSignature` ก่อนรัน ใช้บัญชีเดสก์ท็อปปกติตลอดการทดสอบ

## รันทดสอบ

```powershell
.\experiments\m1-1\Run-Probes.ps1 -Mode Inventory
.\experiments\m1-1\Run-Probes.ps1 -Mode Direct3D
.\experiments\m1-1\Run-Probes.ps1 -Mode Minecraft
.\experiments\m1-1\Run-Probes.ps1 -Mode Benchmark
.\experiments\m1-1\Summarize-Probes.ps1
.\artifacts\m1-1\adlx_probe.exe init-only
.\artifacts\m1-1\adlx_probe.exe
```

โหมด Minecraft ต้องมีหน้าต่างเกม Java ที่ผู้ใช้เปิดไว้เพียงหน้าต่างเดียวใน desktop session เดียวกับโพรบ โหมด Benchmark เปิด workload ของตัวเองสี่รอบ สคริปต์สรุปอ่าน CSV อ้างอิง Direct3D และ JSONL ของ benchmark แล้วเขียน `summary.json` ในไดเรกทอรี artifacts เก็บ CSV ที่ได้จากรอบก่อนแยกออกก่อนทดสอบซ้ำ สคริปต์จะปฏิเสธการเขียนทับไฟล์ capture ที่มีอยู่
