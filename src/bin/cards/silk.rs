
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_stm32::i2c::{Error, I2c, Master};
use embassy_stm32::mode::Async;
use embassy_stm32::timer::one_pulse::Ext;
use embassy_stm32::{Peri, bind_interrupts, i2c, peripherals};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::pubsub::{DynPublisher, DynSubscriber, Publisher};

use crate::bmi270::Bmi2;
use crate::bmi270::config;
use crate::bmi270::types::{Data, PwrCtrl};
use crate::drivers::mcp23017::{Output, OutputPin, Pin, PinGroup, PinId};


#[embassy_executor::task]
async fn imu(mut bmi : Bmi2::<512>, publisher : DynPublisher::<'static, Data>) {
    let chip_id = bmi.get_chip_id().await;
    // Initialize the senor.
    bmi.init(&config::BMI270_CONFIG_FILE).await;
    // Enable power for the accelerometer and the gyroscope.
    let pwr_ctrl = PwrCtrl { aux_en: false, gyr_en: true, acc_en: true, temp_en: false };
    bmi.set_pwr_ctrl(pwr_ctrl).await.unwrap();
    loop {
        let data = bmi.get_data().await;
        if let Ok(d) = data {
            publisher.publish(d).await;
        }
        embassy_time::Timer::after(embassy_time::Duration::from_millis(25)).await;
    }
}

pub struct Silk {
    imu : Option<Bmi2::<512>>,
    ls_0 : LevelShifter<0x20>,
    ls_1 : LevelShifter<0x20>,
    ls_2 : LevelShifter<0x20>,
    ls_3 : LevelShifter<0x20>,
    ls_4 : LevelShifter<0x20>,
    ls_5 : LevelShifter<0x20>,
    ls_6 : LevelShifter<0x20>,
}

pub struct SilkImu {
    bmi : Bmi2::<512>
}

pub struct LevelShifter<const A : u8> {
    i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    sel_pins : PinGroup<2, Output, A>,
    level : OutputLevel,
}

impl<const A : u8> LevelShifter<A> {
    pub fn new<S0 : PinId, S1 : PinId>(i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>, sel0 : Pin<S0, Output, A>, sel1 : Pin<S1, Output, A>, level : OutputLevel) -> Self {
        let mut group: PinGroup<2, Output, A> = PinGroup::new(i2c.clone());
        group.add_pin(0, sel0);
        group.add_pin(1, sel1);

        return LevelShifter{
            i2c : i2c,
            sel_pins : group,
            level : level,
        } 
    }

    pub async fn set_level(&mut self, level : OutputLevel) {
        self.level = level;
        match self.level {
            OutputLevel::Lvl3V3 => {
                self.sel_pins.set_all([true, false]).await.unwrap();
            },
            OutputLevel::Lvl5V => {
                self.sel_pins.set_all([false, true]).await.unwrap();
            },
            OutputLevel::Lvl12V => {
                self.sel_pins.set_all([true, true]).await.unwrap();
            },
            OutputLevel::LvlExt => {
                self.sel_pins.set_all([false, false]).await.unwrap();
            }
        }
    }

}

pub enum OutputLevel {
    Lvl3V3,
    Lvl5V,
    Lvl12V,
    LvlExt
}

