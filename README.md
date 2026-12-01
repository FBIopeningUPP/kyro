# Kyro

![Kyro Cover](./image/cover.png)

Kyro is a tiny open-source **nRF52840** BLE / 802.15.4 dev module (`18 × 49 × 0.8 mm`) with a **Sharp LS011B7DH03** 1.1" (160×68) Memory LCD mounted right on top of the board. It's a 4-layer ENIG PCB (white soldermask, black silkscreen) with a mid-mount USB-C port, Li-Ion battery charging, a 2.4 GHz chip antenna, and 38 castellated pads around the edges so you can use it standalone or solder it straight onto another PCB.

To keep the footprint compact without cramming the screen off to the side, the Sharp glass sits on a small 3D-printed 4-corner cradle right over the nRF52840 and passives. Power is handled by a TI **BQ25185** Li-Ion charger with power-path, a **TPS7A0230** `3.0 V` LDO, and a **TPS22917** load switch (`LCD_3V0`) so firmware can completely shut off the display rail during sleep. The 10-pin `0.5 mm` FPC loops out the bottom into the **FH34SRJ-10S** ZIF connector, and the sides of the bracket stay recessed so all 38 castellations are easy to reach with a soldering iron.

## How to Use It

1. **Print and mount the cradle:** Print [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl) (SLA/MJF is cleanest, or FDM at 0.1 mm layer height) and tack the 4 corner feet onto the empty pads on the PCB with a drop of CA glue or thin double-sided tape.
2. **Connect the display:** Open the latch on `J1` (`FH34SRJ-10S`), slide in the LS011B7DH03's 10-pin FPC tail, close the latch, and snap the `0.75 mm` glass into the cradle.
3. **Power & flash:** Plug in USB-C (`USB1`) or hook a Li-Ion cell up to `VBAT`. `SWDIO`, `SWDCLK`, and `RESET` are all broken out on the edge castellations for flashing and debugging.
4. **Drop it on another board (optional):** All 38 pads sit on a `1.60 mm` pitch, with the full pinout printed right on the bottom silkscreen.

## Gallery

### 3D Renders

![Kyro Exploded View](./image/display_exploded.png)

### 3D Stackup & PCB Layers

![Kyro 3D Exploded Layer Stack](./image/3d_layers.png)

![All PCB Layers Overview](./image/layers/all_layers_overview.png)

![4-Layer Copper X-Ray](./image/layers/copper_xray_composite.png)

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

Full CSV is in [BOM.csv](./BOM.csv) (and the JLCPCB-ready one is in [`production/assembly/kyro-BOM-jlcpcb.csv`](./production/assembly/kyro-BOM-jlcpcb.csv)).

| Designator | Footprint | Qty | Value | Part # / MPN | Link | Unit Cost | Total Cost |
|---|---|---|---|---|---|---|---|
| `U1` | `Nordic_AQFN-73-1EP_7x7mm_P0.5mm` | 1 | `nRF52840-QIAA-R` | `C190794` | [Buy](https://www.lcsc.com/product-detail/C190794.html) | $5.64 | $5.64 |
| `U2` | `WSON-10_L2.2-W2.0-P0.40-BL-EP_TI_DLH0010A` | 1 | `BQ25185DLHR` | `C19725033` | [Buy](https://www.lcsc.com/product-detail/C19725033.html) | $1.57 | $1.57 |
| `U3` | `TI_DQN0004A_X2SON-4_1x1mm_P0.65mm` | 1 | `TPS7A0230PDQNR` | `C2867950` | [Buy](https://www.lcsc.com/product-detail/C2867950.html) | $0.95 | $0.95 |
| `U6` | `SOT-23-6_L2.9-W1.6-P0.95-LS2.8-BR` | 1 | `TPS22917DBVT` | `C2680344` | [Buy](https://www.lcsc.com/product-detail/C2680344.html) | $0.22 | $0.22 |
| `D1` | `USON-10_L2.5-W1.0-P0.50-BL` | 1 | `TPD4E05U06DQAR` | `C138714` | [Buy](https://www.lcsc.com/product-detail/C138714.html) | $0.07 | $0.07 |
| `L1` | `ANT-SMD_L3.2-W1.6` | 1 | `2450AT18A0100001E` | `C17430588` | [Buy](https://www.lcsc.com/product-detail/C17430588.html) | $0.80 | $0.80 |
| `J1` | `FFC-SMD_10P-P0.50_FH34SRJ-10S-0.5SH` | 1 | `FH34SRJ-10S-0.5SH(50)` | `C324723` | [Buy](https://www.lcsc.com/product-detail/C324723.html) | $0.35 | $0.35 |
| `USB1` | `USB-C-SMD_TYPE-C-16P-CB0.8-073` | 1 | `TYPE-C 16P CB0.8 073` | `C2906289` | [Buy](https://www.lcsc.com/product-detail/C2906289.html) | $0.25 | $0.25 |
| `X1` | `CRYSTAL-SMD_4P-L1.6-W1.2-BL` | 1 | `ECS-320-CDX-2152` | `C5686354` | [Buy](https://www.lcsc.com/product-detail/C5686354.html) | $0.45 | $0.45 |
| `U4` | `CRYSTAL-SMD_L1.2-W1.0` | 1 | `ECS-.327-9-1210-TR` | `C2450044` | [Buy](https://www.lcsc.com/product-detail/C2450044.html) | $0.55 | $0.55 |
| `SW1` | `KEY-SMD_B3U-1000PM` | 1 | `B3U-1000P` | `C231329` | [Buy](https://www.lcsc.com/product-detail/C231329.html) | $0.30 | $0.30 |
| `4.7nH1, 10uF1` | `0603` | 2 | `4.7nH / 10uH` | — | [Buy](https://www.lcsc.com/search?q=0603%20inductor) | $0.05 | $0.10 |
| `15nH1` | `0402` | 1 | `15nH` | — | [Buy](https://www.lcsc.com/search?q=0402%2015nH) | $0.04 | $0.04 |
| `C1, C6–C14, C23, C29` | `C_0402_1005Metric` | 12 | `47nF–4.7uF / 100pF` | — | [Buy](https://www.lcsc.com/search?q=0402%20capacitor) | $0.01 | $0.14 |
| `C2–C5` | `C_0603_1608Metric` | 4 | `1uF / 4.7uF / 10uF` | — | [Buy](https://www.lcsc.com/search?q=0603%20capacitor) | $0.02 | $0.09 |
| `C15–C18, C20–C21, C24–C27` | `C_0201_0603Metric` | 10 | `0.5pF–1uF` | — | [Buy](https://www.lcsc.com/search?q=0201%20capacitor) | $0.01 | $0.12 |
| `R1–R4` | `R_0402_1005Metric` | 4 | `0–24` | — | [Buy](https://www.lcsc.com/search?q=0402%20resistor) | $0.01 | $0.04 |
| `R8–R14, R16` | `R_0201_0603Metric` | 8 | `2.2–4.7M` | — | [Buy](https://www.lcsc.com/search?q=0201%20resistor) | $0.01 | $0.08 |
| | | | | | | GRAND TOTAL (PCBA) | $11.77 |

*(Sharp `LS011B7DH03` display panel is sourced separately and plugs into `J1`.)*

## Source Files & Production

- **KiCad 10 Project:** [`/hardware/pcb/`](./hardware/pcb/) (`pcb.kicad_sch`, `pcb.kicad_pcb`, `pcb.kicad_pro`, `pcb.kicad_dru`)
- **Production Files:** [`/production/`](./production/)
  - [`kyro-gerbers.zip`](./production/kyro-gerbers.zip) & [`/production/gerbers/`](./production/gerbers/) — 4-layer Gerbers, PTH/NPTH Excellon drills, drill maps, and `pcb-job.gbrjob`
  - [`/production/assembly/`](./production/assembly/) — [`kyro-BOM-jlcpcb.csv`](./production/assembly/kyro-BOM-jlcpcb.csv), [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv), [`BOM.csv`](./production/assembly/BOM.csv), and [`kyro-schematic.pdf`](./production/assembly/kyro-schematic.pdf)
  - [`/production/3d/`](./production/3d/) — Full board STEP ([`kyro-pcb.step`](./production/3d/kyro-pcb.step)) and printable display cradle ([`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl))
  - [`kyro-drc-report.json`](./production/kyro-drc-report.json) — KiCad DRC output (`0` unconnected items)
- **Libraries & 3D Models:** [`/libs/`](./libs/)
- **Renders & Layer Views:** [`/image/`](./image/) and [`/image/layers/`](./image/layers/)

### Build Instructions

1. **Order the PCBs:** Upload [`/production/kyro-gerbers.zip`](./production/kyro-gerbers.zip) to JLCPCB / PCBWay. Pick **4-layer**, **0.8 mm thickness**, **ENIG**, **white soldermask**, **black silkscreen**, and turn on **castellated holes** (`0.09 mm` min trace/space, `0.15 mm` min drill).
2. **Assemble it:** Hand [`kyro-BOM-jlcpcb.csv`](./production/assembly/kyro-BOM-jlcpcb.csv) and [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv) to the fab for PCBA, or use a stencil and hot plate at home (hand-soldering the `AQFN-73` nRF52840 and `0201` RF parts without paste is no fun).
3. **Put the screen on:** Print [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl), stick the 4 corner feet onto the board, slide the LS011B7DH03 FPC into `J1`, and clip the glass into the cradle.

## Sanity Checks

- ESD protection (`TPD4E05U06`) on `USB_P`, `USB_N`, `CC1`, and `CC2`, plus `5.1 kΩ` CC pull-downs (`R13`, `R14`).
- 3×3 GND via array under the `nRF52840` center pad, coplanar GND via fence along the `2.4 GHz` antenna trace to `L1`, and 4-layer GND stitching across the board (`0` DRC unconnected items).
- `BQ25185` Li-Ion charger/power-path + `TPS7A0230` 3.0 V LDO + `TPS22917` load-switched display rail (`LCD_3V0`) + `BAT_ADC` resistor divider.
- Display cradle clears all SMD components, the `FH34SRJ-10S` latch, and all 38 side castellations.
