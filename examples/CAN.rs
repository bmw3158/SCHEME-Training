#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::peripherals::*;
use embassy_stm32::{Config, bind_interrupts, can, rcc};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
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

    let peripherals = embassy_stm32::init(config);
    //pb12, pb13
    let mut can = can::CanConfigurator::new(peripherals.FDCAN2, peripherals.PB5, peripherals.PB6, Irqs);
    //pb5 pb6
    // 250k bps
    can.set_bitrate(250_000);

    //let mut can = can.into_internal_loopback_mode();
    let mut can = can.into_normal_mode();

    info!("CAN Configured");
    let data  = [0xFF, 0xBB, 0xCC, 0xDD, 0x11, 0x22, 0x33, 0x44];
    let frame = can::frame::Frame::new_standard(0x00AC, &data).unwrap();
    info!("Writing frame");
    

    loop {
        _ = can.write(&frame).await;
        info!("Frame written");

        // match can.read().await {
        //     Ok(envelope) => {
        //         let (rx_frame, ts) = envelope.parts();
        //         let delta = (ts - last_read_ts).as_millis();
        //         last_read_ts = ts;
        //         info!(
        //             "Rx: {:x} {:x} {:x} {:x} --- NEW {}",
        //             rx_frame.data()[0],
        //             rx_frame.data()[1],
        //             rx_frame.data()[2],
        //             rx_frame.data()[3],
        //             delta,
        //         )
        //     }
        //     Err(_err) => error!("Error in frame"),
        // }

        Timer::after_millis(1000).await;
    }
}