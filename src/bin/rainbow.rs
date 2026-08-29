#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
mod drivers;
mod cards;
mod bmi270;
use embassy_executor::Spawner;
use embassy_stm32::{Config, bind_interrupts, can, dma, gpio::{Level, Output, Speed}, i2c, peripherals::{DMA1_CH1, DMA1_CH4, DMA1_CH5, FDCAN1, FDCAN2, I2C1}, rcc};
use embassy_time::Timer;
use panic_probe as _;
use scheme_firmware::{resources::*, split_resources, util};

use crate::cards::shutdown;

bind_interrupts!(struct IrqsI2C1 {
    I2C1_EV => i2c::EventInterruptHandler<I2C1>;
    I2C1_ER => i2c::ErrorInterruptHandler<I2C1>;
    DMA1_STREAM4 => dma::InterruptHandler<DMA1_CH4>;
    DMA1_STREAM5 => dma::InterruptHandler<DMA1_CH5>;

});

bind_interrupts!(struct IrqsADC {
    DMA1_STREAM1 => dma::InterruptHandler<DMA1_CH1>;
});


bind_interrupts!(struct IrqsCAN1 {
    FDCAN1_IT0 => can::IT0InterruptHandler<FDCAN1>;
    FDCAN1_IT1 => can::IT1InterruptHandler<FDCAN1>;
});

bind_interrupts!(struct IrqsCAN2 {
    FDCAN2_IT0 => can::IT0InterruptHandler<FDCAN2>;
    FDCAN2_IT1 => can::IT1InterruptHandler<FDCAN2>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = Config::default();
    config.rcc.hse = Some(rcc::Hse {
        freq: embassy_stm32::time::Hertz(25_000_000),
        mode: rcc::HseMode::Oscillator,
    });
    config.rcc.mux.fdcansel = rcc::mux::Fdcansel::HSE;
    {
        use embassy_stm32::rcc::*;
        config.rcc.hsi = Some(HSIPrescaler::DIV1);
        config.rcc.csi = true;
        config.rcc.pll1 = Some(Pll {
            source: PllSource::HSI,
            prediv: PllPreDiv::DIV4,
            mul: PllMul::MUL50,
            fracn: None,
            divp: Some(PllDiv::DIV2),
            divq: Some(PllDiv::DIV8), // SPI1 cksel defaults to pll1_q
            divr: None,
        });
        config.rcc.pll2 = Some(Pll {
            source: PllSource::HSI,
            prediv: PllPreDiv::DIV4,
            mul: PllMul::MUL50,
            fracn: None,
            divp: Some(PllDiv::DIV8), // 100mhz
            divq: None,
            divr: None,
        });
        config.rcc.sys = Sysclk::PLL1_P; // 400 Mhz
        config.rcc.ahb_pre = AHBPrescaler::DIV2; // 200 Mhz
        config.rcc.apb1_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.apb2_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.apb3_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.apb4_pre = APBPrescaler::DIV2; // 100 Mhz
        config.rcc.voltage_scale = VoltageScale::Scale1;
        config.rcc.mux.adcsel = mux::Adcsel::PLL2_P;
    }

    let p = embassy_stm32::init(config);
    let r = split_resources!(p);

    // PARIFERAL INITIALIZATION

    let shutdown = shutdown::from_slot0(r.slot0, p.DMA1_CH4, p.DMA1_CH5, p.FDCAN1, p.FDCAN2);
   
    loop {
        //use the card api to blink a rainbow
    }
}