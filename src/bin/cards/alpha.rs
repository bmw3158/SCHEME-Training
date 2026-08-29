use embassy_stm32::{Peri, PeripheralType, adc::{Adc, AnyAdcChannel}, gpio::Pin, i2c::{I2c, Master}, mode::Async, peripherals::{ADC1, PC0}};
use embassy_embedded_hal::shared_bus::{asynch::i2c::I2cDevice};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embedded_hal_async::i2c::{self, I2c as _};
use scheme_firmware::resources;


pub struct AlphaCard {
    pub adc0 : AnalogChannel<0>,
    pub adc1 : AnalogChannel<0>,
    pub adc2 : AnalogChannel<0>,
    pub adc3 : AnalogChannel<0>,
    pub adc4 : AnalogChannel<1>,
    pub adc5 : AnalogChannel<1>,
    pub adc6 : AnalogChannel<1>,
    pub adc7 : AnalogChannel<1>,
    pub adc8 : AnalogChannel<2>,
    pub adc9 : AnalogChannel<2>,
    pub adc10 : AnalogChannel<2>,
    pub adc11 : AnalogChannel<2>,
    pub adc12 : AnalogChannel<3>,
    pub adc13 : AnalogChannel<3>,
}

impl AlphaCard {
    pub fn new(i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>) -> Self {
        let lsv = 3.2; // set a little lower then A3V3 rail to account for any losses
        AlphaCard {
            //ch0
            adc0 : AnalogChannel::new(lsv, 0b0101000, 0b0101100, 0x70,  i2c.clone()),
            adc1 : AnalogChannel::new(lsv, 0b0101001, 0b0101101, 0x70, i2c.clone()),
            adc2 : AnalogChannel::new(lsv, 0b0101010, 0b0101110, 0x70, i2c.clone()),
            adc3 : AnalogChannel::new(lsv, 0b0101011, 0b0101111, 0x70, i2c.clone()),
            //ch1
            adc4 : AnalogChannel::new(lsv, 0b0101000, 0b0101100, 0x70, i2c.clone()),
            adc5 : AnalogChannel::new(lsv, 0b0101001, 0b0101101, 0x70, i2c.clone()),
            adc6 : AnalogChannel::new(lsv, 0b0101010, 0b0101110, 0x70, i2c.clone()),
            adc7 : AnalogChannel::new(lsv, 0b0101011, 0b0101111, 0x70, i2c.clone()),
            //ch2
            adc8 : AnalogChannel::new(lsv, 0b0101000, 0b0101100, 0x70, i2c.clone()),
            adc9 : AnalogChannel::new(lsv, 0b0101001, 0b0101101, 0x70, i2c.clone()),
            adc10 : AnalogChannel::new(lsv, 0b0101010, 0b0101110, 0x70, i2c.clone()),
            adc11 : AnalogChannel::new(lsv, 0b0101011, 0b0101111, 0x70, i2c.clone()),
            //ch3
            adc12 : AnalogChannel::new(lsv, 0b0101000, 0b0101100, 0x70, i2c.clone()),
            adc13 : AnalogChannel::new(lsv, 0b0101001, 0b0101101, 0x70, i2c.clone()),
        }
    }
}

pub struct SerialMuxChannel  {
    channel : u8,
    address : u8,
    i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>
}

impl SerialMuxChannel {
    pub fn new(channel : u8, address : u8, i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>) -> Self {
        SerialMuxChannel {
            channel,
            address,
            i2c : i2c
        }
    }

    pub async fn select(&mut self) {
        let channel_byte: u8 = 1 << self.channel;
        self.i2c.write(self.address, &[channel_byte]).await;
    }
}
pub struct AnalogChannel<const C: u8> {
    pub mux_channel : SerialMuxChannel,
    pub divider : VoltageDivider,
    pub filter  : SignalFilter
} 

impl<const C: u8> AnalogChannel<C> {
    pub fn new(low_side_voltage : f32, div_pot_addr : u8, flt_pot_addr : u8, mux_addr : u8, i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>) -> Self {
        AnalogChannel{
            mux_channel : SerialMuxChannel::new(C, mux_addr, i2c.clone()),
            divider : VoltageDivider::new(div_pot_addr, low_side_voltage, i2c.clone()),
            filter : SignalFilter::new(flt_pot_addr, i2c.clone())
        }
    }

    pub async fn configure(&mut self, input_voltage : f32, cutoff : CutoffFrequency) {
        self.mux_channel.select().await;
        self.divider.set_from_input_voltage(input_voltage).await;
        self.filter.set_cutoff(cutoff).await;
    }

    pub async fn config_default(&mut self) {
        self.configure(self.divider.low_side_voltage, CutoffFrequency::Freq1kHz).await;
    }
}

pub struct VoltageDivider {
    pub address : u8,
    pub low_side_voltage : f32,
    pub i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>
}

impl VoltageDivider {
    pub fn new(address : u8, low_side_voltage : f32, i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>) -> Self {
        VoltageDivider{
            address,
            low_side_voltage,
            i2c 
        }
    }

    //this defaults to mirroring
    pub async fn set_ivr(&mut self, mirror_to_ivr : bool) {
        let mirror_byte: u8 = if !mirror_to_ivr { 0x80 } else { 0x00 };
        self.i2c.write(self.address, &[0x02, mirror_byte]).await;
    }

    pub async fn set_division_raw(&mut self, value : u8) {
        self.i2c.write(self.address, &[0x00, value]).await;
    }

    pub async fn set_division(&mut self, scalar : f32) {
        let wr: u8 = ((scalar * 127.0) as u8).min(127);
        self.set_division_raw(wr).await;
    }

    pub async fn set_from_input_voltage(&mut self, input_voltage : f32) {
        self.set_division(input_voltage / self.low_side_voltage).await;
    }
}

pub struct SignalFilter {
    pub address : u8,
    i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>
}

enum CutoffFrequency {
    Freq547Hz,
    Freq1kHz,
    Freq2kHz,
    Freq3kHz,
    Freq10kHz,
    Freq30kHz,
    Freq100kHz,
    Freq140kHz,
    NoCutoff
} 

impl CutoffFrequency {
    pub fn get_wiper_positions(&self) -> (u16, u16) {
        match self {
            CutoffFrequency::Freq547Hz => (256, 256),
            CutoffFrequency::Freq1kHz => (82, 238),
            CutoffFrequency::Freq2kHz => (41, 119),
            CutoffFrequency::Freq3kHz => (26, 79),
            CutoffFrequency::Freq10kHz => (8, 24),
            CutoffFrequency::Freq30kHz => (4, 12),
            CutoffFrequency::Freq100kHz => (3, 8),
            CutoffFrequency::Freq140kHz => (1, 1),
            CutoffFrequency::NoCutoff => (0, 0)
        }
    }
}
//http://sim.okawa-denshi.jp/en/OPstool.php 4700p c1, 1800p c2
impl SignalFilter {
    pub fn new(address : u8, i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>) -> Self {
        SignalFilter{
            address : address,
            i2c : i2c
        }
    }

    fn write_cmd(reg_addr: u8, value: u16) -> u8 {
        let d8 = ((value >> 8) & 0x01) as u8;
        (reg_addr << 4) | d8
        // reg_addr goes into AD3:AD0
        // C1:C0 = 00, so bits 3:2 stay 0
        // D8 goes into bit 0
    }   

    pub async fn set_raw(&mut self, r1: u16, r2: u16) {
        let buf = [
            Self::write_cmd(0x00, r1),      // volatile wiper 0
            (r1 & 0xFF) as u8,
            Self::write_cmd(0x01, r2),      // volatile wiper 1
            (r2 & 0xFF) as u8,
        ];

        self.i2c.write(self.address, &buf).await;
    }

    pub async fn set_ohms(&mut self, r1_ohms: f32, r2_ohms: f32) {
        let r_total = 100_000.0; // The total resistance of the potentiometer
        let r1_value = (((r1_ohms / r_total) * 256.0) as u16).min(256);
        let r2_value = (((r2_ohms / r_total) * 256.0) as u16).min(256);
        self.set_raw(r1_value, r2_value).await;
    }

    pub async fn set_cutoff(&mut self, cutoff: CutoffFrequency) {
        let (r1, r2) = cutoff.get_wiper_positions();
        self.set_raw(r1, r2).await;
    }
    
}

// pub struct Amplifier {
//     pub address : u8,
//     i2c : I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>
// }

// impl Amplifier {
//     pub fn new(id : u8) -> Self {
//         Amplifier{
//             id
//         }
//     }
// }