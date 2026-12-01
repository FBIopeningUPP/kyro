# Kyro

![Kyro Cover](./image/cover.png)

Kyro is a tiny `18 × 49 mm` **nRF52840** board with a **Sharp LS011B7DH03** 1.1" memory LCD floating right over the PCB. It's a 0.8 mm 4-layer ENIG board with a mid-mount USB-C, Li-Ion charging, a 2.4 GHz chip antenna, and 38 castellated pads on the sides—so you can run it standalone or just solder the whole module straight onto another board.

I didn't want to make the board twice as big just to fit a screen next to the chip, so the Sharp glass sits on a little 3D-printed bracket right over the nRF52840 and passives. The 10-pin flex loops around the bottom into the **FH34SRJ-10S** ZIF connector, and I left the middle sides of the bracket recessed so you don't burn plastic trying to solder the side castellations. For power, a **BQ25185** takes USB-C / Li-Ion power-path into a **TPS7A0230** `3.0 V` LDO, and there's a **TPS22917** load switch on `LCD_3V0` so you can completely kill display power when sleeping.

## How to Use It

1. **Print the bracket:** Print [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl) (SLA/MJF comes out cleanest, or 0.1 mm FDM) and tack the 4 corner feet onto the board with a tiny bit of superglue or double-sided tape.
2. **Hook up the screen:** Flip up the latch on `J1`, slide the Sharp display's 10-pin flex in, lock it down, and drop the glass into the bracket.
3. **Power & flash:** Plug in USB-C (`USB1`) or a 1S Li-Ion on `VBAT`, then flash it over `SWDIO` / `SWDCLK` (or USB bootloader).
4. **Solder it onto something (optional):** All 38 side pads are on a `1.60 mm` pitch with the full pinout silkscreened on the bottom.

## Gallery

### 3D Renders

![Kyro Exploded View](./image/display_exploded.png)

### 3D Stackup & PCB Layers

![Kyro 3D Exploded Layer Stack](./image/3d_layers.png)

![All PCB Layers Overview](./image/layers/all_layers_overview.png)

<details>
<summary>Copper Layers (Full Res)</summary>

| Layer | Preview | Layer | Preview |
|---|---|---|---|
| **F.Cu** (Top Copper) | ![F.Cu](./image/layers/01_F_Cu.png) | **In1.Cu** (Inner 1) | ![In1.Cu](./image/layers/02_In1_Cu.png) |
| **In2.Cu** (Inner 2) | ![In2.Cu](./image/layers/03_In2_Cu.png) | **B.Cu** (Bottom Copper) | ![B.Cu](./image/layers/04_B_Cu.png) |

</details>

### Schematic

![Kyro Schematic](./image/schematic.png)

## Bill of Materials (BoM)

Full CSV is in [BOM.csv](./BOM.csv) (JLCPCB-ready CSV in [`production/assembly/kyro-BOM-jlcpcb.csv`](./production/assembly/kyro-BOM-jlcpcb.csv), Semikart BOM upload CSV in [`kyro-BOM-semikart.csv`](./production/assembly/kyro-BOM-semikart.csv), and copy-paste pipe list for Semikart Search by Multiple Parts in [`semikart-search-parts.txt`](./production/assembly/semikart-search-parts.txt)).

| Designator | Footprint | Qty | Value | Part # / MPN (LCSC) | DigiKey India | Unit Cost | Total Cost |
|---|---|---|---|---|---|---|---|
| `U1` | `Nordic_AQFN-73-1EP_7x7mm_P0.5mm` | 1 | `nRF52840-QIAA-R` | `C190794` | [Buy](https://www.digikey.in/en/products/detail/nordic-semiconductor-asa/NRF52840-QIAA-R/8595561) | $5.64 | $5.64 |
| `U2` | `WSON-10_L2.2-W2.0-P0.40-BL-EP_TI_DLH0010A` | 1 | `BQ25185DLHR` | `C19725033` | [Buy](https://www.digikey.in/en/products/result?keywords=BQ25185DLHR) | $1.57 | $1.57 |
| `U3` | `TI_DQN0004A_X2SON-4_1x1mm_P0.65mm` | 1 | `TPS7A0230PDQNR` | `C2867950` | [Buy](https://www.digikey.in/en/products/result?keywords=TPS7A0230PDQNR) | $0.95 | $0.95 |
| `U6` | `SOT-23-6_L2.9-W1.6-P0.95-LS2.8-BR` | 1 | `TPS22917DBVT` | `C2680344` | [Buy](https://www.digikey.in/en/products/result?keywords=TPS22917DBVT) | $0.22 | $0.22 |
| `D1` | `USON-10_L2.5-W1.0-P0.50-BL` | 1 | `TPD4E05U06DQAR` | `C138714` | [Buy](https://www.digikey.in/en/products/result?keywords=TPD4E05U06DQAR) | $0.07 | $0.07 |
| `L1` | `ANT-SMD_L3.2-W1.6` | 1 | `2450AT18A0100001E` | `C17430588` | [Buy](https://www.digikey.in/en/products/result?keywords=2450AT18A0100001E) | $0.80 | $0.80 |
| `J1` | `FFC-SMD_10P-P0.50_FH34SRJ-10S-0.5SH` | 1 | `FH34SRJ-10S-0.5SH(50)` | `C324723` | [Buy](https://www.digikey.in/en/products/result?keywords=FH34SRJ-10S-0.5SH%2850%29) | $0.35 | $0.35 |
| `USB1` | `USB-C-SMD_TYPE-C-16P-CB0.8-073` | 1 | `TYPE-C 16P CB0.8 073` *(alt: `USB4500-03-0-A`)* | `C2906289` | [Buy](https://www.digikey.in/en/products/result?keywords=USB4500-03-0-A) | $0.25 | $0.25 |
| `X1` | `CRYSTAL-SMD_4P-L1.6-W1.2-BL` | 1 | `ECS-320-CDX-2152` | `C5686354` | [Buy](https://www.digikey.in/en/products/result?keywords=ECS-320-CDX-2152) | $0.45 | $0.45 |
| `U4` | `CRYSTAL-SMD_L1.2-W1.0` | 1 | `ECS-.327-9-1210-TR` | `C2450044` | [Buy](https://www.digikey.in/en/products/result?keywords=ECS-.327-9-1210-TR) | $0.55 | $0.55 |
| `SW1` | `KEY-SMD_B3U-1000PM` | 1 | `B3U-1000P` | `C231329` | [Buy](https://www.digikey.in/en/products/detail/aratas-formerly-omron-components/B3U-1000P/1815595) | $0.30 | $0.30 |
| `4.7nH1, 10uF1` | `0603` | 2 | `4.7nH` (`MLG0603P4N7HT000`) / `10uH` (`MLZ1608N100LT000`) | — | [4.7nH](https://www.digikey.in/en/products/result?keywords=MLG0603P4N7HT000) / [10uH](https://www.digikey.in/en/products/result?keywords=MLZ1608N100LT000) | $0.05 | $0.10 |
| `15nH1` | `0402` | 1 | `15nH` (`AIMC-0402-15NJ-T`) | — | [Buy](https://www.digikey.in/en/products/result?keywords=AIMC-0402-15NJ-T) | $0.04 | $0.04 |
| `C1, C6–C14, C23, C29` | `C_0402_1005Metric` | 12 | `47nF–4.7uF / 100pF` | — | [Buy](https://www.digikey.in/en/products/filter/ceramic-capacitors/60) | $0.01 | $0.14 |
| `C2–C5` | `C_0603_1608Metric` | 4 | `1uF / 4.7uF / 10uF` | — | [Buy](https://www.digikey.in/en/products/filter/ceramic-capacitors/60) | $0.02 | $0.09 |
| `C15–C18, C20–C21, C24–C27, C30` | `C_0201_0603Metric` | 11 | `0.5pF–4.7uF` | — | [Buy](https://www.digikey.in/en/products/filter/ceramic-capacitors/60) | $0.01 | $0.14 |
| `R1–R4` | `R_0402_1005Metric` | 4 | `0–24` | — | [Buy](https://www.digikey.in/en/products/filter/chip-resistor-surface-mount/52) | $0.01 | $0.04 |
| `R8–R14, R16–R17` | `R_0201_0603Metric` | 9 | `2.2–4.7M` | — | [Buy](https://www.digikey.in/en/products/filter/chip-resistor-surface-mount/52) | $0.01 | $0.09 |
| | | | | | | GRAND TOTAL (PCBA) | $11.80 |

*(Sharp `LS011B7DH03` display panel is sourced separately and plugs into `J1`. Links point to [DigiKey India](https://www.digikey.in) for easy single-unit / Cut-Tape sourcing in India; `USB1` uses LCSC `C2906289` on the PCB footprint, with GCT `USB4500-03-0-A` listed as the closest 16-pin 0.8 mm mid-mount DigiKey equivalent—verify pad alignment before swapping.)*

## Source Files & Production

- **KiCad 10 Project:** [`/hardware/pcb/`](./hardware/pcb/) (`pcb.kicad_sch`, `pcb.kicad_pcb`, `pcb.kicad_pro`, `pcb.kicad_dru`)
- **Production Files:** [`/production/`](./production/)
  - [`kyro-gerbers.zip`](./production/kyro-gerbers.zip) & [`/production/gerbers/`](./production/gerbers/) — 4-layer Gerbers, PTH/NPTH Excellon drills, drill maps, and `pcb-job.gbrjob`
  - [`/production/assembly/`](./production/assembly/) — [`kyro-BOM-jlcpcb.csv`](./production/assembly/kyro-BOM-jlcpcb.csv), [`kyro-BOM-semikart.csv`](./production/assembly/kyro-BOM-semikart.csv), [`semikart-search-parts.txt`](./production/assembly/semikart-search-parts.txt), [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv), [`BOM.csv`](./production/assembly/BOM.csv), and [`kyro-schematic.pdf`](./production/assembly/kyro-schematic.pdf)
  - [`/production/3d/`](./production/3d/) — Full board STEP ([`kyro-pcb.step`](./production/3d/kyro-pcb.step)) and printable display cradle ([`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl))
  - [`kyro-drc-report.json`](./production/kyro-drc-report.json) — KiCad DRC output (`0` DRC errors, `0` unconnected items)
- **Libraries & 3D Models:** [`/libs/`](./libs/)
- **Renders & Layer Views:** [`/image/`](./image/) and [`/image/layers/`](./image/layers/)

### Build Instructions

1. **Order the boards:** Throw [`/production/kyro-gerbers.zip`](./production/kyro-gerbers.zip) into JLCPCB or PCBWay—4-layer, `0.8 mm`, ENIG, white mask, black silk, and check the castellated holes option (`0.09 mm` min trace/space, `0.15 mm` min drill).
2. **Assemble:** Use [`kyro-BOM-jlcpcb.csv`](./production/assembly/kyro-BOM-jlcpcb.csv) + [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv) for PCBA, or grab a stencil and hot plate (you definitely don't want to hand-solder an `AQFN-73` and `0201`s with just an iron).
3. **Mount the screen:** Print [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl), glue the 4 feet down, plug the flex into `J1`, and pop the LCD in.

## Sanity Checks

- ESD protection (`TPD4E05U06`) on the USB lines (`USB_P`, `USB_N`, `CC1`, `CC2`) plus `5.1 kΩ` CC resistors (`R13`, `R14`) so USB-C actually enumerates.
- 3×3 GND via grid under the `nRF52840` center pad, via fence along the `2.4 GHz` trace out to `L1`, `6.5 × 6.5 mm` all-layer copper keepout under the `2450AT18A0100001E` chip antenna, and 4-layer GND stitching (`0` DRC errors, `0` unconnected items).
- `BQ25185` Li-Ion charger (with fixed `10 kΩ` `R17` on `TS/MR` so no external thermistor is required) + `TPS7A0230` 3.0 V LDO + `TPS22917` display power switch (`LCD_3V0`) + `4.7 µF` `DECUSB` decoupling (`C30`) + `BAT_ADC` divider to check battery voltage.
- Display bracket clears all the tall parts underneath, leaves the `J1` latch reachable, and doesn't get in the way of the 38 side pads.
