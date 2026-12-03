# Kyro

![Kyro Cover](./image/cover.png)

Kyro is a tiny 18 x 49 mm nRF52840 board with a 1.1 inch Sharp LS011B7DH03 memory LCD floating right on top of it. It's a 0.8 mm 4-layer board with mid-mount USB-C, Li-Ion charging, a 2.4 GHz chip antenna and 38 castellated pads on the sides so you can use it standalone or just solder it straight onto another board.

I didn't want to make the board twice as wide just to fit a screen next to the MCU so I stuck the Sharp glass on a little 3D-printed cradle right over the nRF52840 and passives. The 10-pin flex loops around the bottom into the ZIF connector, and I recessed the middle sides of the bracket so you don't accidentally melt plastic while soldering the castellations. Power runs from USB-C or a battery through a BQ25185 into a 3.0 V LDO with a TPS22917 load switch to shut off the screen when sleeping.

## How to put it together

1. Grab [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl) or the [Onshape doc](https://cad.onshape.com/documents/bb464bc4d12915de705d3d72/w/314e0da330b6c5d8c82403e7/e/41c206b2e5068b39419b440e?renderMode=0&uiState=6b11abd27240a714f27d281e), print it out and tack the 4 feet onto the board with a drop of superglue
2. Pop open the latch on `J1`, slide the screen flex in and lock it back down
3. Drop the LCD glass into the cradle
4. Order the PCB with [`/production/kyro-gerbers.zip`](./production/kyro-gerbers.zip) on [Robu PCB Services](https://robu.in/services) (4-layer 0.8 mm HASL, 0.09 mm trace/space, 0.15 mm drill, castellated holes)
5. Reflow it using [`BOM.csv`](./production/assembly/BOM.csv) and [`kyro-CPL-pos.csv`](./production/assembly/kyro-CPL-pos.csv) with a stencil and hot plate since doing an AQFN-73 and 0201s by hand is pretty rough
6. Plug in USB-C or a 1S Li-Ion on `VBAT` and flash [`/firmware/`](./firmware/) over `SWDIO` and `SWDCLK`

## Pictures

![Kyro Exploded View](./image/display_exploded.png)

![Kyro 3D Exploded Layer Stack](./image/3d_layers.png)

![All PCB Layers Overview](./image/layers/all_layers_overview.png)

<details>
<summary>Copper layers full res</summary>

| Layer | Preview | Layer | Preview |
|---|---|---|---|
| **F.Cu** (Top) | ![F.Cu](./image/layers/01_F_Cu.png) | **In1.Cu** (Inner 1) | ![In1.Cu](./image/layers/02_In1_Cu.png) |
| **In2.Cu** (Inner 2) | ![In2.Cu](./image/layers/03_In2_Cu.png) | **B.Cu** (Bottom) | ![B.Cu](./image/layers/04_B_Cu.png) |

</details>

![Kyro Schematic](./image/schematic.png)

## Files and CAD

- **Onshape 3D CAD:** [Kyro Assembly on Onshape](https://cad.onshape.com/documents/bb464bc4d12915de705d3d72/w/314e0da330b6c5d8c82403e7/e/41c206b2e5068b39419b440e?renderMode=0&uiState=6b11abd27240a714f27d281e)
- **3D Models:** [`/production/3d/`](./production/3d/) with [`kyro-full-assembly.step`](./production/3d/kyro-full-assembly.step), [`kyro-pcb.step`](./production/3d/kyro-pcb.step), [`Sharp_LS011B7DH03_Bracket.step`](./production/3d/Sharp_LS011B7DH03_Bracket.step) and [`Sharp_LS011B7DH03_Bracket.stl`](./production/3d/Sharp_LS011B7DH03_Bracket.stl)
- **KiCad 10 files:** [`/hardware/pcb/`](./hardware/pcb/) (`pcb.kicad_sch`, `pcb.kicad_pcb`, `pcb.kicad_pro`, `pcb.kicad_dru`)
- **Production files:** [`/production/`](./production/), [`kyro-gerbers.zip`](./production/kyro-gerbers.zip), [`/production/gerbers/`](./production/gerbers/), [`/production/assembly/`](./production/assembly/) (`BOM.csv`, `kyro-CPL-pos.csv`, [`kyro-schematic.pdf`](./production/assembly/kyro-schematic.pdf)) and [`kyro-drc-report.json`](./production/kyro-drc-report.json) (0 DRC errors, 0 unconnected items)
- **Firmware:** [`/firmware/`](./firmware/) minimal `embassy-nrf` bringup for the nRF52840 and Sharp LCD (`src/main.rs`, untested)
- **Libraries and renders:** [`/libs/`](./libs/), [`/image/`](./image/) and [`/image/layers/`](./image/layers/)

## Quick hardware notes

- USB data and CC lines go through a `TPD4E05U06` ESD chip with `5.1 kΩ` CC pulldowns (`R13`, `R14`) so USB-C works properly
- 3x3 GND via grid under the `nRF52840` center pad, via fence along the `2.4 GHz` trace out to `L1`, a `6.5 x 6.5 mm` copper keepout under the antenna and 4-layer ground stitching everywhere
- Fixed `10 kΩ` resistor (`R17`) on `BQ25185` `TS/MR` so it charges fine without an external thermistor, `C30` on `DECUSB` (`4.7 uF`) and `R10`/`R11` to check battery voltage on `BAT_ADC`

## BOM

Main CSV is [`BOM.csv`](./BOM.csv) and copied identically to [`production/assembly/BOM.csv`](./production/assembly/BOM.csv).

| Designator | Part | Footprint | Qty | Order Qty (Min) | MPN | Link | Unit Price (INR) | Total (INR) |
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
| `DISP1` | Sharp LS011B7DH03 1.08in Memory LCD | `Sharp_LS011B7DH03` | 1 | 1 | `LS011B7DH03` | [Link](https://www.digikey.in/en/products/result?keywords=LS011B7DH03) | ₹700.00 | ₹700.00 |
| `MECH1` | 3D-Printed Display Bracket (filament) | `Custom_3D_Print` | 1 | 1 | `Sharp_LS011B7DH03_Bracket` | [Link](https://printlegion.hackclub.com/) | ₹10.00 | ₹10.00 |
| `PCB1` | 4-Layer HASL PCB Fabrication (Robu.in) | `18x49x0.8mm_4L_HASL` | 1 | 1 | `KYRO-4L-HASL` | [Link](https://robu.in/services) | ₹1800.00 | ₹1800.00 |
| — | GST (18% on LionCircuits Parts Kit) | — | 1 | 1 | `GST-18PCT` | [Link](https://www.lioncircuits.com/) | ₹558.68 | ₹558.68 |
| — | Shipping (LionCircuits Parts Kit) | — | 1 | 1 | `SHIPPING` | [Link](https://www.lioncircuits.com/) | ₹0.00 | ₹0.00 |
| | | | | | | **Total including shipping** | | **₹6,172.45** |

Parts total ₹3,103.77 on LionCircuits (free shipping) + ₹558.68 GST = ₹3,662.00, plus ₹1,800.00 for the 4-layer HASL PCB from Robu, ₹700.00 for the Sharp screen on DigiKey India and ₹10.00 for filament, coming out to ₹6,172.45 total.
