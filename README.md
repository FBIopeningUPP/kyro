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

Full Fabricate-ready BOM CSV is in [BOM.csv](./BOM.csv) (identical copy in [`production/assembly/BOM.csv`](./production/assembly/BOM.csv)).

| Designator | Component / Description | Footprint | Qty | Order Qty (Min) | MPN | Link | Unit Price (INR) | Total (INR) |
|---|---|---|---:|---:|---|---|---:|---:|
| `U1` | nRF52840-QIAA-R | `Nordic_AQFN-73-1EP_7x7mm_P0.5mm` | 1 | 1 | `NRF52840-QIAA-R` | [Link](https://www.digikey.in/en/products/detail/nordic-semiconductor-asa/NRF52840-QIAA-R/8595561) | ₹1483.51 | ₹1483.51 |
| `U2` | BQ25185DLHR | `WSON-10_L2.2-W2.0-P0.40-BL-EP_TI_DLH0010A` | 1 | 1 | `BQ25185DLHR` | [Link](https://www.digikey.in/en/products/result?keywords=BQ25185DLHR) | ₹412.96 | ₹412.96 |
| `U3` | TPS7A0230PDQNR | `TI_DQN0004A_X2SON-4_1x1mm_P0.65mm` | 1 | 1 | `TPS7A0230PDQNR` | [Link](https://www.digikey.in/en/products/result?keywords=TPS7A0230PDQNR) | ₹249.88 | ₹249.88 |
| `U6` | TPS22917DBVT | `SOT-23-6_L2.9-W1.6-P0.95-LS2.8-BR` | 1 | 1 | `TPS22917DBVT` | [Link](https://www.digikey.in/en/products/result?keywords=TPS22917DBVT) | ₹57.87 | ₹57.87 |
| `D1` | TPD4E05U06DQAR | `USON-10_L2.5-W1.0-P0.50-BL` | 1 | 5 | `TPD4E05U06DQAR` | [Link](https://www.digikey.in/en/products/result?keywords=TPD4E05U06DQAR) | ₹18.41 | ₹18.41 |
| `L1` | 2450AT18A0100001E | `ANT-SMD_L3.2-W1.6` | 1 | 1 | `2450AT18A0100001E` | [Link](https://www.digikey.in/en/products/result?keywords=2450AT18A0100001E) | ₹210.43 | ₹210.43 |
| `J1` | FH34SRJ-10S-0.5SH(50) | `FFC-SMD_10P-P0.50_FH34SRJ-10S-0.5SH` | 1 | 1 | `FH34SRJ-10S-0.5SH(50)` | [Link](https://www.digikey.in/en/products/result?keywords=FH34SRJ-10S-0.5SH%2850%29) | ₹92.06 | ₹92.06 |
| `USB1` | USB4500-03-0-A (USB-C 16P 0.8mm) | `USB-C-SMD_TYPE-C-16P-CB0.8-073` | 1 | 1 | `USB4500-03-0-A` | [Link](https://www.digikey.in/en/products/result?keywords=USB4500-03-0-A) | ₹65.76 | ₹65.76 |
| `X1` | ECS-320-CDX-2152 | `CRYSTAL-SMD_4P-L1.6-W1.2-BL` | 1 | 1 | `ECS-320-CDX-2152` | [Link](https://www.digikey.in/en/products/result?keywords=ECS-320-CDX-2152) | ₹118.36 | ₹118.36 |
| `U4` | ECS-.327-9-1210-TR | `CRYSTAL-SMD_L1.2-W1.0` | 1 | 1 | `ECS-.327-9-1210-TR` | [Link](https://www.digikey.in/en/products/result?keywords=ECS-.327-9-1210-TR) | ₹144.67 | ₹144.67 |
| `SW1` | B3U-1000P | `KEY-SMD_B3U-1000PM` | 1 | 1 | `B3U-1000P` | [Link](https://www.digikey.in/en/products/detail/aratas-formerly-omron-components/B3U-1000P/1815595) | ₹78.91 | ₹78.91 |
| `4.7nH1` | 4.7nH Inductor 0603 | `0603` | 1 | 1 | `CI160808-4N7D` | [Link](https://www.digikey.in/en/products/result?keywords=CI160808-4N7D) | ₹13.15 | ₹13.15 |
| `10uF1` | 10uH Inductor 0603 | `0603` | 1 | 1 | `MLZ1608N100LT000` | [Link](https://www.digikey.in/en/products/result?keywords=MLZ1608N100LT000) | ₹13.15 | ₹13.15 |
| `15nH1` | 15nH Inductor 0402 | `0402` | 1 | 1 | `AIMC-0402-15NJ-T` | [Link](https://www.digikey.in/en/products/result?keywords=AIMC-0402-15NJ-T) | ₹10.52 | ₹10.52 |
| `C2` | 10uF MLCC 0603 | `C_0603_1608Metric` | 1 | 10 | `GRM188R61A106KE69D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM188R61A106KE69D) | ₹7.89 | ₹7.89 |
| `C4` | 4.7uF MLCC 0603 | `C_0603_1608Metric` | 1 | 1 | `CL10A475KP8NNNC` | [Link](https://www.digikey.in/en/products/result?keywords=CL10A475KP8NNNC) | ₹5.26 | ₹5.26 |
| `C3,C5` | 1uF MLCC 0603 | `C_0603_1608Metric` | 2 | 2 | `CC0603KRX7R7BB105` | [Link](https://www.digikey.in/en/products/result?keywords=CC0603KRX7R7BB105) | ₹5.26 | ₹10.52 |
| `C10,C29` | 4.7uF MLCC 0402 | `C_0402_1005Metric` | 2 | 10 | `GRM155R60J475ME47D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM155R60J475ME47D) | ₹5.26 | ₹10.52 |
| `C1` | 2.2uF MLCC 0402 | `C_0402_1005Metric` | 1 | 10 | `GRM155R61A225KE95D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM155R61A225KE95D) | ₹5.26 | ₹5.26 |
| `C8,C11,C23` | 1uF MLCC 0402 | `C_0402_1005Metric` | 3 | 10 | `C0402C105K8PACTU` | [Link](https://www.digikey.in/en/products/result?keywords=C0402C105K8PACTU) | ₹2.63 | ₹7.89 |
| `C6,C12,C13,C14` | 100nF MLCC 0402 | `C_0402_1005Metric` | 4 | 10 | `GRM155R71C104KA88D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM155R71C104KA88D) | ₹2.63 | ₹10.52 |
| `C9` | 47nF MLCC 0402 | `C_0402_1005Metric` | 1 | 100 | `GRM155R71H473KE14D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM155R71H473KE14D) | ₹2.63 | ₹2.63 |
| `C7` | 100pF MLCC 0402 | `C_0402_1005Metric` | 1 | 10 | `GRM1555C1H101JA01D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM1555C1H101JA01D) | ₹2.63 | ₹2.63 |
| `C30` | 4.7uF MLCC 0201 | `C_0201_0603Metric` | 1 | 10 | `GRM035R60J475ME15D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM035R60J475ME15D) | ₹5.26 | ₹5.26 |
| `C25,C26` | 1uF MLCC 0201 | `C_0201_0603Metric` | 2 | 10 | `GRM033R61A105ME15D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM033R61A105ME15D) | ₹2.63 | ₹5.26 |
| `C27` | 100nF MLCC 0201 | `C_0201_0603Metric` | 1 | 10 | `GRM033Z71C104ME14D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM033Z71C104ME14D) | ₹2.63 | ₹2.63 |
| `C24` | 470pF (500pF) MLCC 0201 | `C_0201_0603Metric` | 1 | 10 | `GRM0335C1H471JE01D` | [Link](https://www.digikey.in/en/products/result?keywords=GRM0335C1H471JE01D) | ₹2.63 | ₹2.63 |
| `C15,C16,C17,C18` | 12pF MLCC 0201 | `C_0201_0603Metric` | 4 | 10 | `CBR02C120F3GAC` | [Link](https://www.digikey.in/en/products/result?keywords=CBR02C120F3GAC) | ₹2.63 | ₹10.52 |
| `C21` | 0.8pF RF MLCC 0201 | `C_0201_0603Metric` | 1 | 1 | `GJM0335C1HR80WB01D` | [Link](https://www.digikey.in/en/products/result?keywords=GJM0335C1HR80WB01D) | ₹5.26 | ₹5.26 |
| `C20` | 0.5pF RF MLCC 0201 | `C_0201_0603Metric` | 1 | 1 | `GJM0335C1HR50WB01D` | [Link](https://www.digikey.in/en/products/result?keywords=GJM0335C1HR50WB01D) | ₹5.26 | ₹5.26 |
| `R1` | 24 Ohm Resistor 0402 | `R_0402_1005Metric` | 1 | 10 | `RC0402FR-0724RL` | [Link](https://www.digikey.in/en/products/result?keywords=RC0402FR-0724RL) | ₹2.63 | ₹2.63 |
| `R2` | 5.9k Resistor 0402 | `R_0402_1005Metric` | 1 | 10 | `RC0402FR-075K9L` | [Link](https://www.digikey.in/en/products/result?keywords=RC0402FR-075K9L) | ₹2.63 | ₹2.63 |
| `R3,R4` | 0 Ohm Jumper 0402 | `R_0402_1005Metric` | 2 | 2 | `RC0402JR-070RL` | [Link](https://www.digikey.in/en/products/result?keywords=RC0402JR-070RL) | ₹2.63 | ₹5.26 |
| `R8,R13,R14` | 5.1k Resistor 0201 | `R_0201_0603Metric` | 3 | 10 | `RC0201FR-075K1L` | [Link](https://www.digikey.in/en/products/result?keywords=RC0201FR-075K1L) | ₹2.63 | ₹7.89 |
| `R9` | 4.7M Resistor 0201 | `R_0201_0603Metric` | 1 | 10 | `RC0201JR-074M7L` | [Link](https://www.digikey.in/en/products/result?keywords=RC0201JR-074M7L) | ₹2.63 | ₹2.63 |
| `R10` | 2.2M Resistor 0201 | `R_0201_0603Metric` | 1 | 1 | `RC0201JR-072M2L` | [Link](https://www.digikey.in/en/products/result?keywords=RC0201JR-072M2L) | ₹2.63 | ₹2.63 |
| `R11` | 680k Resistor 0201 | `R_0201_0603Metric` | 1 | 10 | `RC0201FR-07680KL` | [Link](https://www.digikey.in/en/products/result?keywords=RC0201FR-07680KL) | ₹2.63 | ₹2.63 |
| `R12,R17` | 10k Resistor 0201 | `R_0201_0603Metric` | 2 | 2 | `RC0201FR-0710KL` | [Link](https://www.digikey.in/en/products/result?keywords=RC0201FR-0710KL) | ₹2.63 | ₹5.26 |
| `R16` | 2.2 Ohm Resistor 0201 | `R_0201_0603Metric` | 1 | 10 | `RC0201FR-072R2L` | [Link](https://www.digikey.in/en/products/result?keywords=RC0201FR-072R2L) | ₹2.63 | ₹2.63 |
| `DISP1` | Sharp LS011B7DH03 1.08in Memory LCD (backorder/wait for source) | `Sharp_LS011B7DH03` | 1 | 1 | `LS011B7DH03` | [Link](https://www.digikey.in/en/products/result?keywords=LS011B7DH03) | ₹700.00 | ₹700.00 |
| `MECH1` | 3D-Printed Display Bracket (PLA/Resin Filament pro-rated) | `Custom_3D_Print` | 1 | 1 | `Sharp_LS011B7DH03_Bracket` | [Link](https://printlegion.hackclub.com/) | ₹10.00 | ₹10.00 |
| `PCB1` | 4-Layer HASL PCB Fabrication (Robu.in) | `18x49x0.8mm_4L_HASL` | 1 | 1 | `KYRO-4L-HASL` | [Link](https://robu.in/services) | ₹1800.00 | ₹1800.00 |
| — | GST (18% on LionCircuits Parts Kit) | — | 1 | 1 | `GST-18PCT` | [Link](https://www.lioncircuits.com/) | ₹558.68 | ₹558.68 |
| — | Shipping (LionCircuits Parts Kit - Free) | — | 1 | 1 | `SHIPPING` | [Link](https://www.lioncircuits.com/) | ₹0.00 | ₹0.00 |
| | | | | | | **Total including shipping** | | **₹6,172.45** |

### Cost Summary (1-Board Kit — India Sourcing)

| Line Item | Amount |
|---|---:|
| Electronic Components (LionCircuits — 1 board) | ₹3,103.77 |
| Shipping (LionCircuits Parts Kit) | Free (₹0.00) |
| Subtotal (Parts + Shipping) | ₹3,103.77 |
| GST (18% on Parts Kit) | ₹558.68 |
| *LionCircuits Parts Order Total* | *₹3,662.00* |
| 4-Layer HASL PCB Fabrication ([Robu.in](https://robu.in/services)) | ₹1,800.00 |
| Sharp `LS011B7DH03` Memory LCD ([DigiKey India](https://www.digikey.in/en/products/result?keywords=LS011B7DH03)) | ₹700.00 |
| 3D-Printed Display Bracket ([Printing Legion](https://printlegion.hackclub.com/) / pro-rated filament) | ₹10.00 |
| **Total including shipping** | **₹6,172.45** |

*(All electronic part links point to [DigiKey India](https://www.digikey.in) for sourcing in India. `USB1` uses LCSC `C2906289` pad geometry on the PCB footprint, with GCT `USB4500-03-0-A` listed as the 16-pin 0.8 mm mid-mount DigiKey equivalent—verify pad alignment before soldering.)*

## Source Files & Production

- **KiCad 10 Project:** [`/hardware/pcb/`](./hardware/pcb/) (`pcb.kicad_sch`, `pcb.kicad_pcb`, `pcb.kicad_pro`, `pcb.kicad_dru`)
- **Production Files:** [`/production/`](./production/)
  - [`kyro-gerbers.zip`](./production/kyro-gerbers.zip) & [`/production/gerbers/`](./production/gerbers/) — 4-layer Gerbers, PTH/NPTH Excellon drills, drill maps, and `pcb-job.gbrjob`
  - [`/production/assembly/`](./production/assembly/) — [`BOM.csv`](./production/assembly/BOM.csv), [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv), and [`kyro-schematic.pdf`](./production/assembly/kyro-schematic.pdf)
  - [`/production/3d/`](./production/3d/) — Full assembly STEP ([`kyro-full-assembly.step`](./production/3d/kyro-full-assembly.step)), bare PCB+electronics STEP ([`kyro-pcb.step`](./production/3d/kyro-pcb.step)), and printable display cradle ([`Sharp_LS011B7DH03_Bracket.step`](./production/3d/Sharp_LS011B7DH03_Bracket.step), [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl))
  - [`kyro-drc-report.json`](./production/kyro-drc-report.json) — KiCad DRC output (`0` DRC errors, `0` unconnected items)
- **Firmware (bringup, untested):** [`/firmware/`](./firmware/) — Minimal `embassy-nrf` Rust crate for `nRF52840` + `Sharp LS011B7DH03` (`src/main.rs`)
- **Libraries & 3D Models:** [`/libs/`](./libs/)
- **Renders & Layer Views:** [`/image/`](./image/) and [`/image/layers/`](./image/layers/)

### Build Instructions

1. **Order the boards:** Upload [`/production/kyro-gerbers.zip`](./production/kyro-gerbers.zip) to [Robu.in PCB Services](https://robu.in/services) (4-layer, `0.8 mm`, HASL, `₹1,800`) or any fab supporting `0.09 mm` trace/space, `0.15 mm` min drill, and castellated holes.
2. **Assemble:** Use [`BOM.csv`](./production/assembly/BOM.csv) + [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv) for PCBA, or grab a stencil and hot plate (you definitely don't want to hand-solder an `AQFN-73` and `0201`s with just an iron).
3. **Mount the screen:** Print [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl), glue the 4 feet down, plug the flex into `J1`, and pop the LCD in.

## Sanity Checks

- ESD protection (`TPD4E05U06`) on the USB lines (`USB_P`, `USB_N`, `CC1`, `CC2`) plus `5.1 kΩ` CC resistors (`R13`, `R14`) so USB-C actually enumerates.
- 3×3 GND via grid under the `nRF52840` center pad, via fence along the `2.4 GHz` trace out to `L1`, `6.5 × 6.5 mm` all-layer copper keepout under the `2450AT18A0100001E` chip antenna, and 4-layer GND stitching (`0` DRC errors, `0` unconnected items).
- `BQ25185` Li-Ion charger (with fixed `10 kΩ` `R17` on `TS/MR` so no external thermistor is required) + `TPS7A0230` 3.0 V LDO + `TPS22917` display power switch (`LCD_3V0`) + `4.7 µF` `DECUSB` decoupling (`C30`) + `BAT_ADC` divider to check battery voltage.
- Display bracket clears all the tall parts underneath, leaves the `J1` latch reachable, and doesn't get in the way of the 38 side pads.
