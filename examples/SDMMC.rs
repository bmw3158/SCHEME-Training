#![no_std]
#![no_main]

use chrono::Duration;
use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::sdmmc::{DataBlock, Sdmmc};
use embassy_stm32::time::{Hertz, mhz};
use embassy_stm32::{Config, bind_interrupts, peripherals, sdmmc};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    SDMMC2 => sdmmc::InterruptHandler<peripherals::SDMMC2>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let mut config = Config::default();
    {
        use embassy_stm32::rcc::*;
        config.rcc.hsi = Some(HSIPrescaler::DIV1);
        config.rcc.csi = true;
        config.rcc.pll1 = Some(Pll {
            source: PllSource::HSI,
            prediv: PllPreDiv::DIV4,
            mul: PllMul::MUL50,
            divp: Some(PllDiv::DIV2),
            divq: Some(PllDiv::DIV4), // default clock chosen by SDMMCSEL. 200 Mhz
            divr: None,
        });
        config.rcc.sys = Sysclk::PLL1_P; // 400 Mhz
        config.rcc.ahb_pre = AHBPrescaler::DIV2; // 200 Mhz
        config.rcc.apb1_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.apb2_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.apb3_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.apb4_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.voltage_scale = VoltageScale::Scale1;
        config.rcc.mux.sdmmcsel = mux::Sdmmcsel::PLL1_Q;
    }
    let p = embassy_stm32::init(config);
    info!("Hello World!");

    let mut sdmmc = Sdmmc::new_4bit(
        p.SDMMC2,
        Irqs,
        p.PD6,
        p.PD7,
        p.PB14,
        p.PB15,
        p.PG11,
        p.PB4,
        Default::default(),
    );

    // Should print 400kHz for initialization
    info!("Configured clock: {}", sdmmc.clock().0);

    let res = sdmmc.init_sd_card(Hertz::mhz(25)).await;
    if (res.is_err()) {
        error!("Error initializing SD card: {:?}", res);
        loop {}
    }
    info!("A");
    let card = unwrap!(sdmmc.card());
    info!("Card: {:#?}", Debug2Format(card));
    let addr = 0x00000001;
    let mut data = [0u8; 512];
    data[0] = 0xAC;
    data[1] = 0xF3;
    sdmmc.write_block(addr,&DataBlock{0: data} ).await.unwrap();
    info!("Wrote block");
    let mut readblock = DataBlock{0: [0u8; 512]};
    sdmmc.read_block(addr, &mut readblock).await.unwrap();
    info!("Read block: {:?}", &readblock.0[0..16]);
    loop {}
}
