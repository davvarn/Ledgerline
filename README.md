<p align="center">
  <img src="assets/logo.png" alt="Ledgerline logo" width="110" />
</p>

<h1 align="center">Ledgerline</h1>

<p align="center">
  <strong>Fast, calm, 100% local personal budgeting and money-tracking desktop app built in Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/davvarn/Ledgerline/releases/latest">
    <img src="https://img.shields.io/badge/Download-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-186A52?style=for-the-badge" alt="Download Ledgerline for Windows, macOS, and Linux" />
  </a>
  <a href="https://ko-fi.com/davvarn">
    <img src="https://img.shields.io/badge/Support%20on-Ko--fi-FF5E5B?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi" />
  </a>
</p>

---

## Why Ledgerline?

Ledgerline is a lightweight native desktop application (`eframe`/`egui`) designed to be effortless for both younger and older users—with **zero cloud accounts, zero subscriptions, and zero telemetry**. Everything is stored locally on your own computer.

## Screenshots

### Overview & 50 / 30 / 20 Budgeting
![Ledgerline Overview](assets/screenshots/overview.png)

### Forecast, What-If Simulator & Net Worth
![Ledgerline Forecast & Net Worth](assets/screenshots/forecast.png)

## Features

- **Multi-Format Statement Import:** Drag-and-drop or browse **CSV, TSV, Excel (`.xlsx`, `.xls`, `.ods`), and PDF** bank statements with automatic delimiter, encoding, date, and amount detection.
- **Smart Recurring Payment Detection:** Automatically spots repeating monthly bills (rent, salary, loans, utilities, subscriptions) while filtering out variable payment processors and everyday retail (e.g. Klarna, Swish, grocery stores).
- **Flexible Budgeting Modes:** Switch seamlessly between **50 / 30 / 20**, **Zero-Based / Envelopes**, and **Safe-to-Spend** (monthly, weekly, and daily allowance after fixed bills & savings).
- **Low-Friction Tracking:** Fast manual entry, **Split Transactions** across categories, **Shared Household (50/50)** expense tracking, custom **Merchant Rules**, company filtering, and bulk select-all actions.
- **Savings Goals & Sinking Funds:** Track emergency funds, vacations, and irregular expenses with live progress bars, automatic ETA calculations, and quick deposits.
- **Forecast & Net Worth:** Interactive non-destructive **What-If Scenario Simulator** (test income, expense, or extra savings changes) alongside an **Assets vs. Liabilities** Net Worth tracker with debt payoff timelines.
- **Polished Exports & Data Portability:** Export styled **Excel workbooks (`.xlsx`) with native charts and formulas**, printable **A4 PDF reports**, **CSV**, and full **JSON backups**.
- **5 Languages Built In:** Switch live between **English, Español, Deutsch, Français, and Svenska**—including localized demo data.
- **Accessible & Calm UI:** Light and Dark themes, **Aa+ Larger Text** mode, and calm, constructive visual feedback.

## Privacy

All transactions, budgets, rules, goals, and accounts are saved automatically in `ledgerline_data.json` right next to the executable. No data ever leaves your computer.

## Building from Source

Requires [Rust](https://www.rust-lang.org/tools/install) (stable toolchain):

```bash
# Run tests
cargo test

# Build optimized release binary
cargo build --release

# Run Ledgerline
cargo run --release
```

On Windows, the release executable is generated at `target/release/ledgerline.exe` (or double-click `Start Ledgerline.bat`).

## Support

If you find Ledgerline helpful, you can support development here:
- [ko-fi.com/davvarn](https://ko-fi.com/davvarn)

## License

MIT License — see [LICENSE](LICENSE) for details.
