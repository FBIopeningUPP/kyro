#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_nrf::saadc::{self, Saadc};
use embassy_nrf::spim::{self, Spim};
use embassy_nrf::{bind_interrupts, peripherals};
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    SPIM3 => spim::InterruptHandler<peripherals::SPI3>;
    SAADC => saadc::InterruptHandler;
});

const LCD_WIDTH: usize = 160;
const LCD_HEIGHT: usize = 68;
const BYTES_PER_LINE: usize = LCD_WIDTH / 8; // 20 bytes/row

// Sharp LS011B7DH03 commands (LSB-first wire order, reversed for MSB-first SPIM)
const CMD_WRITE_LINE: u8 = 0x01;
const CMD_CLEAR_ALL: u8 = 0x04;

/// Clear the entire Sharp LS011B7DH03 display (SCS is active HIGH).
async fn lcd_clear(spi: &mut Spim<'_, peripherals::SPI3>, cs: &mut Output<'_>) {
    let pkt = [CMD_CLEAR_ALL.reverse_bits(), 0x00];
    cs.set_high();
    Timer::after_micros(6).await;
    let _ = spi.write(&pkt).await;
    Timer::after_micros(2).await;
    cs.set_low();
}

/// Write all 68 rows (1..=68) from a packed 1bpp framebuffer (0 = black, 1 = light).
async fn lcd_flush(
    spi: &mut Spim<'_, peripherals::SPI3>,
    cs: &mut Output<'_>,
    fb: &[[u8; BYTES_PER_LINE]; LCD_HEIGHT],
) {
    // 1 cmd byte + 68 * (1 addr + 20 pixel + 1 dummy) + 1 final dummy = 1498 bytes
    let mut buf = [0u8; 2 + LCD_HEIGHT * (2 + BYTES_PER_LINE)];
    buf[0] = CMD_WRITE_LINE.reverse_bits();
    let mut idx = 1;

    for (row, line) in fb.iter().enumerate() {
        buf[idx] = ((row as u8) + 1).reverse_bits();
        idx += 1;
        for &b in line.iter() {
            buf[idx] = b.reverse_bits();
            idx += 1;
        }
        buf[idx] = 0x00;
        idx += 1;
    }
    buf[idx] = 0x00;

    cs.set_high();
    Timer::after_micros(6).await;
    let _ = spi.write(&buf).await;
    Timer::after_micros(2).await;
    cs.set_low();
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());
    info!("kyro bringup starting");

    // 1. Enable TPS22917 load switch (LCD_EN = P0.25) to power LCD_3V0 rail
    let _lcd_en = Output::new(p.P0_25, Level::High, OutputDrive::Standard);
    Timer::after_millis(10).await;

    // 2. Configure Sharp LS011B7DH03 control pins (active-high SCS on P0.21)
    let mut lcd_cs = Output::new(p.P0_21, Level::Low, OutputDrive::Standard);
    let mut lcd_vcom = Output::new(p.P0_22, Level::Low, OutputDrive::Standard);
    let _lcd_disp = Output::new(p.P0_23, Level::High, OutputDrive::Standard);

    // 3. Hardware SPI3 on SCLK = P0.19, MOSI = P0.20 (Sharp max ~2 MHz; 1 MHz safe)
    let mut spi_cfg = spim::Config::default();
    spi_cfg.frequency = spim::Frequency::M1;
    let mut spi = Spim::new_txonly(p.SPI3, Irqs, p.P0_19, p.P0_20, spi_cfg);

    // 4. SAADC on BAT_ADC = P0.04 (AIN2 via 2.2M / 680k divider on SYS)
    let ch_cfg = saadc::ChannelConfig::single_ended(p.P0_04);
    let mut saadc = Saadc::new(p.SAADC, Irqs, saadc::Config::default(), [ch_cfg]);
    saadc.calibrate().await;

    // 5. Clear screen and draw a minimal border + status stripe test frame
    lcd_clear(&mut spi, &mut lcd_cs).await;

    let mut fb = [[0xFFu8; BYTES_PER_LINE]; LCD_HEIGHT];
    // Top/bottom 2px dark border and vertical side rails
    for r in [0, 1, LCD_HEIGHT - 2, LCD_HEIGHT - 1] {
        fb[r] = [0x00u8; BYTES_PER_LINE];
    }
    for r in 2..(LCD_HEIGHT - 2) {
        fb[r][0] &= 0x3F;
        fb[r][BYTES_PER_LINE - 1] &= 0xFC;
        if (22..46).contains(&r) {
            // Simple center test bar
            for c in 4..16 {
                fb[r][c] = 0x00;
            }
        }
    }
    lcd_flush(&mut spi, &mut lcd_cs, &fb).await;
    info!("LS011B7DH03 initial frame flushed");

    // 6. Toggle EXTCOMIN (P0.22) at 1 Hz to prevent DC bias burn-in and log SYS voltage
    let mut sample = [0i16; 1];
    loop {
        lcd_vcom.toggle();
        saadc.sample(&mut sample).await;
        // 12-bit SAADC with default 0.6V ref * 1/6 gain => 3.6V full scale = 4096 counts
        let ain_mv = (sample[0].max(0) as u32 * 3600) / 4096;
        let sys_mv = (ain_mv * 2880) / 680;
        info!("V_SYS ~ {} mV", sys_mv);
        Timer::after_millis(500).await;
    }
}
