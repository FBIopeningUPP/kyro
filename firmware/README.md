# Kyro Firmware (`embassy-nrf`)

Minimal bringup firmware for **Kyro** (`nRF52840-QIAA-R` + `Sharp LS011B7DH03` 160x68 Memory LCD), written in Rust with `embassy-nrf`.

> **Status:** Untested bringup firmware matching the schematic pinout in `../hardware/pcb/pcb.kicad_sch`.

## Hardware Pin Mapping

| Signal | `nRF52840` Pin | Notes |
|---|---|---|
| `LCD_SCLK` | `P0.19` | SPI3 clock (`1 MHz`) |
| `LCD_MOSI` | `P0.20` | SPI3 data out (`LSB-first` bit-reversed) |
| `LCD_CS` | `P0.21` | `SCS` chip select (active **HIGH**) |
| `LCD_VCOM` | `P0.22` | `EXTCOMIN` 1 Hz polarity toggle |
| `LCD_DISP` | `P0.23` | `DISP` panel output enable (`HIGH`) |
| `LCD_EN` | `P0.25` | `TPS22917` load switch enable (`LCD_3V0`) |
| `BAT_ADC` | `P0.04` (`AIN2`) | `SYS` divider (`2.2 MΩ` / `680 kΩ`) |
| `RST` | `P0.18` | Reset switch `SW1` (`nRESET`) |

## Build & Flash

Requires the ARM Cortex-M4F target and `probe-rs` connected to `SWDIO` / `SWDCLK` (`3V0`, `GND`):

```bash
rustup target add thumbv7em-none-eabihf
cargo build --release
cargo run --release
```
