<p align="center">
  <img src="docs/design/tugma-banner.svg" alt="Tugma ATS — Applicant tracking for small Philippine teams" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-103b34?style=flat-square" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/desktop-Windows%20x64-2474ab?style=flat-square" alt="Windows x64">
  <img src="https://img.shields.io/badge/built%20with-Rust-a75b40?style=flat-square" alt="Built with Rust">
  <img src="https://img.shields.io/badge/status-UI%20preview-08735b?style=flat-square" alt="UI preview">
</p>

<p align="center">
  <strong>Your qualifications matter. Your résumé design is yours.</strong><br>
  A desktop applicant tracking system for Philippine startups and small businesses.
</p>

<p align="center">
  <a href="#application-tour">Application tour</a> ·
  <a href="#résumé-review">Résumé review</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#planned-work">Planned work</a>
</p>

![Tugma hiring overview with four open roles, a five-stage pipeline and the day's interviews](docs/screenshots/overview.png)

<p align="center"><sub>Native Windows app · Fictional workspace in Bacolod City · Sample records</sub></p>

## Application tour

**Version 0.1.0 is a navigable interface preview.** Use the sidebar and the overview links to explore the seven screens. The app runs offline without an account. All names, dates, totals and documents are built-in examples. Import, editing, scheduling and saving are disabled.

| Screen | What you can preview |
| --- | --- |
| **Overview** | Open roles, applicant totals, interviews, offers and recent applications |
| **Job openings** | Four sample roles in Bacolod, Iloilo and Cebu |
| **Applicants** | Ten example profiles with their recruitment source and current stage |
| **Pipeline** | The same ten applicants grouped by hiring stage, from application to hire |
| **Interviews** | A three-day schedule in Philippine time |
| **Résumé parser** | A two-column résumé beside a profile with one date range flagged for review |
| **Settings** | Planned on-device parsing and an inactive cloud assistance switch |

## Résumé review

A designer might put skills in a colored sidebar and work history in a second column. A reviewer needs to see which dates belong to each job. Tugma places the original layout beside the profile so the reviewer can compare them directly.

![A colorful résumé beside a prefilled profile with employment dates marked for confirmation](docs/screenshots/resume.png)

<p align="center"><sub>Both panels are fictional examples. The profile is prefilled. No parsing engine runs in this version.</sub></p>

## Build from source

On Windows x64, install Rust 1.95 or later with the MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK. From the repository root, run

```powershell
cargo run --release --locked
```

Cargo downloads dependencies on the first build. Once cached, you can build and test offline.

```powershell
cargo build --release --locked --offline
cargo test --release --locked --offline
```

Launch `target\release\tugma.exe` to reopen the preview. The interface uses Rust, eframe and egui with the Glow renderer.

## Planned work

- **Offline parsing.** Read résumés on the computer and flag uncertain fields for human review. Test identical qualifications across plain, colorful and multi-column layouts before making accuracy claims.
- **Optional cloud assistance.** Keep local processing available without an account or cloud connection. The current switch is disabled and the app has no upload service.
- **Later integrations.** Explore connections with Workforce HR (HRIS) and ComplyPH. The preview has no access to either application.
