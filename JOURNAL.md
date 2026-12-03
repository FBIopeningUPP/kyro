---
title: "kyro"
github: "https://github.com/FBIopeningUPP/kyro"
description: "kyro is a compact nrf52840 based development board designed specifically for wireless mechanical keyboards running zmk. it features an integrated sharp memory lcd, usb c connectivity, lipo charging with power path management, bluetooth low energy and 38 castellated pins. the entire board is designed from scratch with a bare nrf52840 mcu, using a compact 4 layer pcb with single sided component assembly."
created_at: "2026-12-01"
total_time: "2h 6m"
---

# December 2, 2026: made the schematic and routed the pcb
<!-- fabricate:entry 4310 -->

### designing kyro from scratch

started working on kyro, my own nrf52840 based development board for zmk with an integrated sharp memory lcd.

spent quite a lot of time finding components on lcsc, going through datasheets and finding smaller alternatives to keep the board as compact as possible.

made the entire schematic from scratch including the bare mcu, charging circuit, voltage regulator, usb c, display interface, antenna and all the supporting components. also had to import a bunch of missing symbols and footprints using easyeda2kicad.

made a custom 38 pin castellated footprint and had to redo it multiple times because of the usb c connector dimensions and display placement.

after completing the schematic, started with component placement and routing. fitting everything on a single side of the pcb was kinda painful. went with a 4 layer pcb to make routing easier and worked on the power traces, ground planes, usb differential pairs, rf traces and antenna clearance.

![](https://fabricate.hackclub-assets.com/c0452bf9878ed4cc87cd721008bd03f1ce1989a8421f405eb93d144ba5b482ec/image-png/schematic.png)
![](https://fabricate.hackclub-assets.com/ce3a279bea0529d75005052d8fb5fae3de91f3d286860c304c621eae5cae816a/image-png/all_layers_overview.png)
![](https://fabricate.hackclub-assets.com/8fd28cc2104440077b8c0e35025b34a2d5bb978f4cfabc4d38aa984ccef484af/image-png/display_assembled.png)
![](https://fabricate.hackclub-assets.com/98f49be7fab69379ac36866f543820ee35352bd8f070c29d66c86b9dcc0ae87b/image-png/pcb_top.png)


pretty happy with how compact the board turned out considering the amount of stuff packed into it.

Timelapse: https://lapse.hackclub.com/timelapse/StinTGA442PD
Timelapse: https://lapse.hackclub.com/timelapse/fBjTJqvqrYiz
Timelapse: https://lapse.hackclub.com/timelapse/MAuRoUfXg7M1

**Total time spent: 2h 6m**
