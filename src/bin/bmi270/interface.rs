
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embedded_hal_async::i2c::I2c as _;
use embassy_stm32::{i2c::{Error, I2c, mode}, mode::Async};
use embassy_sync::blocking_mutex::raw::NoopRawMutex;


/// Default I2C address of BMI270
const BMI270_I2C_ADDR: u8 = 0x68;
/// Alternative I2C address when SDO is pulled high
const BMI270_I2C_ADDR_ALT: u8 = 0x69;

pub struct I2cInterface {
    pub i2c: I2cDevice<'static, NoopRawMutex, I2c<'static, Async, mode::Master>>,
    pub address: u8,
}

/// I2c address.
#[derive(Debug, Default, Clone, Copy)]
#[repr(u8)]

pub enum I2cAddr {
    /// Use the default i2c address, 0x68.
    #[default]
    Default = BMI270_I2C_ADDR,
    /// Use alternative 0x69 as the i2c address (selected when SDO is pulled high).
    Alternative = BMI270_I2C_ADDR_ALT,
}

pub trait WriteData {
    // type Error;
    async fn write(&mut self, payload: &mut [u8]) -> Result<(), Error>;
    async fn write_reg(&mut self, register: u8, data: u8) -> Result<(), Error>;
}

pub trait ReadData {
    // type Error;
    async fn read(&mut self, payload: &mut [u8]) -> Result<(), Error>;
    async fn read_reg(&mut self, register: u8) -> Result<u8, Error>;
}

impl WriteData for I2cInterface
{
    async fn write(&mut self, payload: &mut [u8]) -> Result<(), Error> {
        let res = self.i2c.write(self.address, payload).await;
        // if res.is_err() {
        //     return res;
        // }
        return Ok(());
    }

    async fn write_reg(&mut self, register: u8, data: u8) -> Result<(), Error> {
        let payload: [u8; 2] = [register, data];
        let res = self.i2c
            .write(self.address, &payload).await;
        // if res.is_err() {
        //     return res;
        // }
        return Ok(());
    }
}

impl ReadData for I2cInterface {
    async fn read(&mut self, payload: &mut [u8]) -> Result<(), Error> {
        let res = self.i2c
            .write_read(self.address, &[payload[0]], &mut payload[1..]).await;
        // if res.is_err() {
        //     return res;
        // }
        return Ok(());
    }

    async fn read_reg(&mut self, register: u8) -> Result<u8, Error> {
        let mut data = [0];
        let res = self.i2c
            .write_read(self.address, &[register], &mut data).await;
        // if let Err(e) = res {
        //     return Err(e);
        // }
        return Ok(data[0]);
    }
}
