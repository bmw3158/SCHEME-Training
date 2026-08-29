use core::cell::RefCell;

use defmt::info;
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
// use defmt::assert_eq;
use embassy_stm32::{Peri, bind_interrupts, can::CanConfigurator, dma, gpio::{self, Input, Level, Output, Pull, Speed}, i2c::{I2c, Master}, mode::Async, peripherals::{DMA1, DMA1_CH4, DMA1_CH5, FDCAN1, FDCAN2}};
use embassy_sync::{blocking_mutex::raw::ThreadModeRawMutex, mutex::Mutex};
use embassy_time::{Duration, Timer};
use scheme_firmware::{resources::Slot0Resources};
use static_cell::StaticCell;

use crate::{IrqsCAN1, IrqsCAN2, IrqsI2C1, cards::shutdown, drivers::mcp23017::{self, A0, A1, A2, A6, A7, B0, B1, Floating, InputPin, Mcp23017, OutputPin, Pin, PinGroup, PullUp}};
pub static SHUTDOWN_CARD : Mutex<ThreadModeRawMutex, RefCell<Option<ShutdownCard>>> = Mutex::new(RefCell::new(None));

#[derive(PartialEq, Clone, Copy)]
pub enum LedColor {
    Red,
    Yellow,
    Green,
    Cyan,
    Blue,
    Magenta,
    White,
    Off,
} 

impl LedColor {
    pub fn to_rgb(&self) -> (bool, bool, bool) {
        match self {
            LedColor::Red => (true, false, false),
            LedColor::Yellow => (true, true, false),
            LedColor::Green => (false, true, false),
            LedColor::Cyan => (false, true, true),
            LedColor::Blue => (false, false, true),
            LedColor::Magenta => (true, false, true),
            LedColor::White => (true, true, true),
            LedColor::Off => (false, false, false),
        }
    }
}
pub struct ShutdownCard {
    pub imd_detect : Input<'static>,
    pub bms_detect : Input<'static>,
    pub standby : Input<'static>,
    pub bms_ok : Output<'static>,
    pub imd_ok : Output<'static>,
    pub discharge_control : Output<'static>,
    pub precharge_control : Output<'static>,
    pub air_control : Output<'static>,
    pub led_a : PinGroup<3, mcp23017::Output, 0x20>,
    pub led_b : PinGroup<3, mcp23017::Output, 0x20>,
    pub can1_stb : Pin<B0, mcp23017::Output, 0x20>,
    pub can2_stb : Pin<B1, mcp23017::Output, 0x20>,
    pub start_key : Pin<A6, mcp23017::Input<PullUp>, 0x20>,
    pub pref_sel : PinGroup<3, mcp23017::Input<PullUp>, 0x20>,
    pub gpio0 : Pin<A0, mcp23017::Input<Floating>, 0x20>,
    pub gpio1 : Pin<A1, mcp23017::Input<Floating>, 0x20>,
    pub gpio2 : Pin<A2, mcp23017::Input<Floating>, 0x20>,
    pub gpio7 : Pin<A7, mcp23017::Output, 0x20>,

}

pub async fn enable_can(enable : bool) -> Result<(), ()> {
    let card_ref = SHUTDOWN_CARD.lock().await;
    if let Some(card) = &mut *card_ref.borrow_mut() {
        card.can1_stb.set_level(!enable).await?;
        card.can2_stb.set_level(!enable).await?;
        return Ok(());
    }
    Err(())
}

pub fn from_slot0(resources : Slot0Resources, tx_dma : Peri<'static, DMA1_CH4>, rx_dma : Peri<'static, DMA1_CH5>, can1 : Peri<'static, FDCAN1>, can2 : Peri<'static, FDCAN2>) -> (ShutdownCardResources, CanConfigurator<'static>, CanConfigurator<'static>) {

    let i2c: I2c<'_, Async, Master> = I2c::new(
        resources.i2c,
        resources.i2c_scl,
        resources.i2c_sda,
        tx_dma, 
        rx_dma,
        IrqsI2C1,
        Default::default(),
    );
    static SHUTDOWN_I2C_BUS: StaticCell<Mutex<ThreadModeRawMutex, I2c<'static, Async, Master>>> = StaticCell::new();
    let shutdown_i2c_bus: &mut Mutex<ThreadModeRawMutex, I2c<'static, Async, Master>> = SHUTDOWN_I2C_BUS.init(Mutex::new(i2c));

    let shutdown_i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>> =
        I2cDevice::new(shutdown_i2c_bus);
    let gpio_expander: Mcp23017<0x20> = Mcp23017::new(shutdown_i2c);

    let r = ShutdownCardResources {
        imd_detect : Input::new(resources.gpio2, Pull::Down),
        bms_detect : Input::new(resources.gpio3, Pull::Down),
        standby : Input::new(resources.gpio0, Pull::Down),
        bms_ok : Output::new(resources.gpio11, Level::Low, Speed::Low),
        imd_ok : Output::new(resources.gpio10, Level::Low, Speed::Low),
        discharge_control : Output::new(resources.gpio4, Level::Low, Speed::Low),
        precharge_control : Output::new(resources.gpio5, Level::Low, Speed::Low),
        air_control : Output::new(resources.gpio6, Level::Low, Speed::Low),
        gpio_expander,
    };
    let can1 = CanConfigurator::new(can1, resources.gpio13, resources.gpio12, IrqsCAN1);
    let can2 = CanConfigurator::new(can2, resources.gpio15, resources.gpio14, IrqsCAN2);
    (r, can1, can2)
}

    pub async fn init(card: ShutdownCardResources) {
        let card_ref = SHUTDOWN_CARD.lock().await;
        let c = ShutdownCard::new(card).await.unwrap();
        card_ref.replace(Some(c));
    }

    pub async fn standby() -> bool {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &*card_ref.borrow() {
            return card.standby.is_high()
        }
        return false;
    }

    pub async fn imd_detect() -> bool {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &*card_ref.borrow() {
            return card.imd_detect.is_high()
        }
        return false;
    }

    pub async fn bms_detect() -> bool {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &*card_ref.borrow() {
            return card.bms_detect.is_high()
        }
        return false;
    }

    pub async fn set_led_a(color: LedColor) -> Result<(), ()> {
        let (red, green, blue) = color.to_rgb();
        return set_raw_led_a(red, green, blue).await;
    }

    pub async fn set_led_b(color: LedColor) -> Result<(), ()> {
        let (red, green, blue) = color.to_rgb();
        return set_raw_led_b(red, green, blue).await;
    }

    pub async fn set_raw_led_a(red : bool, green : bool, blue : bool) -> Result<(), ()> {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            return card.led_a.set_all([!red, !green, !blue]).await;
        }
        return Err(());
    }

    pub async fn set_raw_led_b(red : bool, green : bool, blue : bool) -> Result<(), ()> {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            return card.led_b.set_all([!red, !green, !blue]).await;
        }
        return Err(());
    }

    pub async fn set_bms_ok(bms_ok: bool) {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            card.bms_ok.set_level(if bms_ok {Level::High} else {Level::Low});
        }
    }

    pub async fn set_imd_ok(imd_ok: bool) {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            card.imd_ok.set_level(if imd_ok {Level::High} else {Level::Low});
        }
    }

    pub async fn is_ready_to_start() -> bool {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            // info!("IMD detect: {}, BMS detect: {}, Standby: {}, Start key: {}", card.imd_detect.is_low(), card.bms_detect.is_low(), card.standby.is_high(), card.start_key.is_low().await.unwrap_or(false));
            return card.imd_detect.is_low() && card.bms_detect.is_low() && card.standby.is_high() && card.start_key.is_low().await.unwrap_or(false);
        }
        return false;
    }

    pub async fn precharge() {
        let card_ref = SHUTDOWN_CARD.lock().await;
        info!("Starting precharge sequence");
        if let Some(card) = &mut *card_ref.borrow_mut() {
            info!("Enabling discharge and precharge");
            card.discharge_control.set_high();
            info!("Waiting for 250ms");
            Timer::after(Duration::from_millis(250)).await;
            info!("Enabling air control");
            card.precharge_control.set_high();
            info!("Waiting for 750ms");
        }
    }

    pub async fn close_airs() {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            card.discharge_control.set_high();
            card.precharge_control.set_high();
            card.air_control.set_high();
        }
    }

    pub async fn discharge() {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            card.discharge_control.set_low();
            card.air_control.set_low();
            card.precharge_control.set_low();
        }
    }

    pub async fn start_key() -> bool {
        let card_ref = SHUTDOWN_CARD.lock().await;
        if let Some(card) = &mut *card_ref.borrow_mut() {
            return card.start_key.is_low().await.unwrap_or(false);
        }
        return false;
    }

    // pub async fn selected_preferences() -> DriverPreferences {
    //     let card_ref = SHUTDOWN_CARD.lock().await;
    //     if let Some(card) = &mut *card_ref.borrow_mut() {
    //         if let Ok(sel) = card.pref_sel.get_all().await {
    //             // info!("Preference selection: {:?}", sel);
    //             let mut dir = cm200_can::Direction::Forward;
    //             if !sel[0] {
    //                 dir = cm200_can::Direction::Reverse;
    //                 info!("Selected reverse direction");
    //             }

    //             match (sel[1], sel[2]) {
    //                 (true, false) => { //mode 3
    //                     defmt::info!("Selected mode 3");
    //                     return DriverPreferences {
    //                         direction: dir,
    //                         drive_mode: scheme_firmware::util::drivetrain_util::DriveMode::PERFORMANCE,
    //                         terrain_type: scheme_firmware::util::drivetrain_util::TerrainType::NoTCS,
    //                         regen_strategy: scheme_firmware::util::drivetrain_util::RegenStrategy::None,
    //                         traction_control_enabled: false
    //                     }
    //                 },
    //                 (true, true) => { // mode 2
    //                     defmt::info!("Selected mode 2");
    //                     return DriverPreferences {
    //                         direction: dir,
    //                         drive_mode: scheme_firmware::util::drivetrain_util::DriveMode::Training,
    //                         terrain_type: scheme_firmware::util::drivetrain_util::TerrainType::NoTCS,
    //                         regen_strategy: scheme_firmware::util::drivetrain_util::RegenStrategy::None,
    //                         traction_control_enabled: false
    //                     }
    //                 },
    //                 _ => { // mode 1
    //                     defmt::info!("Selected mode 1");
    //                     return DriverPreferences {
    //                         direction: dir,
    //                         drive_mode: scheme_firmware::util::drivetrain_util::DriveMode::Limp,
    //                         terrain_type: scheme_firmware::util::drivetrain_util::TerrainType::NoTCS,
    //                         regen_strategy: scheme_firmware::util::drivetrain_util::RegenStrategy::None,
    //                         traction_control_enabled: false
    //                     }
    //                 }
    //             };
    //         }
    //         // return prefs;
    //     }
    //     return DriverPreferences::testing();
    // }

    pub enum SelectedMode {
        Mode1,
        Mode2,
        Mode3
    }


impl ShutdownCard {

    pub async fn new(
        mut shutdown_card_resources : ShutdownCardResources
    ) -> Result<Self, ()> {
        let pins = shutdown_card_resources.gpio_expander.split().await.unwrap();
        let b2 : mcp23017::Pin<mcp23017::B2, mcp23017::Output, 0x20> = pins.b2.into_push_pull_output().await?;
        let b3 : mcp23017::Pin<mcp23017::B3, mcp23017::Output, 0x20> = pins.b3.into_push_pull_output().await?;
        let b4 : mcp23017::Pin<mcp23017::B4, mcp23017::Output, 0x20> = pins.b4.into_push_pull_output().await?;
        let b5 : mcp23017::Pin<mcp23017::B5, mcp23017::Output, 0x20> = pins.b5.into_push_pull_output().await?;
        let b6 : mcp23017::Pin<mcp23017::B6, mcp23017::Output, 0x20> = pins.b6.into_push_pull_output().await?;
        let b7 : mcp23017::Pin<mcp23017::B7, mcp23017::Output, 0x20> = pins.b7;
        let can1_stb : mcp23017::Pin<mcp23017::B0, mcp23017::Output, 0x20> = pins.b0.into_push_pull_output().await?;
        let can2_stb : mcp23017::Pin<mcp23017::B1, mcp23017::Output, 0x20> = pins.b1.into_push_pull_output().await?;
        let start_key : mcp23017::Pin<mcp23017::A6, mcp23017::Input<PullUp>, 0x20> = pins.a6.into_pull_up_input().await?;


        let mut led_a: PinGroup<3, mcp23017::Output, 0x20> = PinGroup::new(shutdown_card_resources.gpio_expander.get_i2c_device());
        led_a.add_pin(0, b2)?;
        led_a.add_pin(1, b3)?;
        led_a.add_pin(2, b4)?;
        let mut led_b: PinGroup<3, mcp23017::Output, 0x20> = PinGroup::new(shutdown_card_resources.gpio_expander.get_i2c_device());
        led_b.add_pin(0, b5)?;
        led_b.add_pin(1, b6)?;
        led_b.add_pin(2, b7)?;

        let mut pref_sel : PinGroup<3, mcp23017::Input<PullUp>, 0x20> = PinGroup::new(shutdown_card_resources.gpio_expander.get_i2c_device());
        pref_sel.add_pin(0, pins.a3.into_pull_up_input().await?)?;
        pref_sel.add_pin(1, pins.a4.into_pull_up_input().await?)?;
        pref_sel.add_pin(2, pins.a5.into_pull_up_input().await?)?;


        let card = ShutdownCard{
            imd_detect: shutdown_card_resources.imd_detect,
            bms_detect: shutdown_card_resources.bms_detect,
            standby: shutdown_card_resources.standby,
            bms_ok: shutdown_card_resources.bms_ok,
            imd_ok: shutdown_card_resources.imd_ok,
            discharge_control: shutdown_card_resources.discharge_control,
            precharge_control: shutdown_card_resources.precharge_control,
            air_control: shutdown_card_resources.air_control,
            led_a,
            led_b,
            can1_stb: can1_stb,
            can2_stb: can2_stb,
            pref_sel,
            gpio0 : pins.a0,
            gpio1: pins.a1,
            gpio2: pins.a2,
            start_key: start_key,
            gpio7: pins.a7

        };
    return Ok(card);
}
}

pub struct ShutdownCardResources {
    pub imd_detect : Input<'static>,
    pub bms_detect : Input<'static>,
    pub standby : Input<'static>,
    pub bms_ok : Output<'static>,
    pub imd_ok : Output<'static>,
    pub discharge_control : Output<'static>,
    pub precharge_control : Output<'static>,
    pub air_control : Output<'static>,
    pub gpio_expander : mcp23017::Mcp23017< 0x20 >
}
