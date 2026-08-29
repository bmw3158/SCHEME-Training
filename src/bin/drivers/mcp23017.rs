use core::marker::PhantomData;

use embassy_embedded_hal::shared_bus::asynch::i2c::{I2cDevice};
use embassy_stm32::{
    i2c::{I2c, Master},
    mode::Async,
};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embedded_hal_async::i2c::I2c as _;
use heapless::{Vec, index_map::FnvIndexMap};

pub struct Mcp23017<const A: u8> {
    i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
}

impl<const A: u8> Mcp23017<A> {
    /// Construct a new driver for a device accessible over the bus.
    pub fn new(
        i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    ) -> Self {
        Self { i2c }
    }

    pub fn get_i2c_device(&self) -> I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>> {
        self.i2c.clone()
    }

    /// Extract individually controllable pins and an interrupt controller from the device.
    ///
    /// Pins A7 and B7 are pre-configured as outputs, as mandated by the
    /// datasheet.
    ///
    /// Errors if communication with the device fails.
    pub async fn split(&mut self) -> Result<Pins<A>, ()> {
        let a7: Pin<A7, Output, A> =
            Pin::<A7, Input<Floating>, A>::new(self.i2c.clone())
                .into_push_pull_output()
                .await?;

        let b7: Pin<B7, Output, A> =
            Pin::<B7, Input<Floating>, A>::new(self.i2c.clone())
                .into_push_pull_output()
                .await?;

        Ok(Pins {
            a0: Pin::<A0, Input<Floating>, A>::new(self.i2c.clone()),
            a1: Pin::<A1, Input<Floating>, A>::new(self.i2c.clone()),
            a2: Pin::<A2, Input<Floating>, A>::new(self.i2c.clone()),
            a3: Pin::<A3, Input<Floating>, A>::new(self.i2c.clone()),
            a4: Pin::<A4, Input<Floating>, A>::new(self.i2c.clone()),
            a5: Pin::<A5, Input<Floating>, A>::new(self.i2c.clone()),
            a6: Pin::<A6, Input<Floating>, A>::new(self.i2c.clone()),
            a7,

            b0: Pin::<B0, Input<Floating>, A>::new(self.i2c.clone()),
            b1: Pin::<B1, Input<Floating>, A>::new(self.i2c.clone()),
            b2: Pin::<B2, Input<Floating>, A>::new(self.i2c.clone()),
            b3: Pin::<B3, Input<Floating>, A>::new(self.i2c.clone()),
            b4: Pin::<B4, Input<Floating>, A>::new(self.i2c.clone()),
            b5: Pin::<B5, Input<Floating>, A>::new(self.i2c.clone()),
            b6: Pin::<B6, Input<Floating>, A>::new(self.i2c.clone()),
            b7,
        })
    }
}

pub struct Pin<I: PinId, M: PinMode, const A: u8> {
    id: PhantomData<I>,
    mode: PhantomData<M>,
    pub registers: Registers<I, A>,
}

impl<I: PinId, const A: u8> Pin<I, Input<Floating>, A> {
    pub(crate) fn new(
        i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    ) -> Self {
        Self {
            id: PhantomData,
            mode: PhantomData,
            registers: Registers::<I, A>::new(i2c),
        }
    }
}

pub enum Bank {
    A,
    B,
}

pub trait PinId {
    const NUMBER: u8;
    const BANK: Bank;
}

pub struct Registers<I: PinId, const A: u8> {
    pin_id: PhantomData<I>,
    i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
}

impl<I: PinId, const A: u8> Registers<I, A> {
    pub(crate) fn new(
        i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    ) -> Self {
        Self {
            pin_id: PhantomData,
            i2c,
        }
    }

    /// I/O Direction Register
    pub const IODIR: u8 = 0x00;
    /// Input Polarity Register
    #[expect(unused)]
    pub const IOPOL: u8 = 0x02;
    /// Interrupt-on-change Control Register
    pub const GPINTEN: u8 = 0x04;
    /// Default Compare Register for Interrupt-on-change
    pub const DEFVAL: u8 = 0x06;
    /// Interrupt Control Register
    pub const INTCON: u8 = 0x08;
    /// Configuration Register
    #[expect(unused)]
    pub const IOCON: u8 = 0x0A;
    /// Pull-up Resistor Configuration Register
    pub const GPPU: u8 = 0x0C;
    /// Interrupt Flag Register
    pub const INTF: u8 = 0x0E;
    /// Interrupt Captured Register
    pub const INTCAP: u8 = 0x10;
    /// Port Register
    pub const GPIO: u8 = 0x12;
    /// Output Latch Register
    #[expect(unused)]
    pub(crate) const OLAT: u8 = 0x14;

    pub async fn set(&mut self, reg: u8, value: bool) -> Result<(), ()> {
        let mut read = [0x00u8; 1];
        self.get_register(reg, &mut read).await?;

        if value {
            read[0] |= 1 << I::NUMBER;
        } else {
            read[0] &= !(1 << I::NUMBER);
        }

        self.set_register(reg, &read).await
    }

    pub async fn get(&mut self, reg: u8) -> Result<bool, ()> {
        let mut read = [0x00u8; 1];
        self.get_register(reg, &mut read).await?;
        Ok((read[0] & (1 << I::NUMBER)) != 0)
    }

    pub async fn get_register(&mut self, reg: u8, read: &mut [u8; 1]) -> Result<(), ()> {
        let res = global_get_register(&mut self.i2c, A, I::BANK, reg, read).await;
        //self.i2c = res.0;
        res
    }

    pub async fn set_register(&mut self, reg: u8, write: &[u8; 1]) -> Result<(), ()> {
        let res = global_set_register(&mut self.i2c, A, I::BANK, reg, write).await;
        //self.i2c = res.0;
        res
    }
}

pub async fn global_set_register(
    i2c: &mut I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    addr: u8,
    bank: Bank,
    reg: u8,
    write: &[u8; 1],
) -> 
    //I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    Result<(), ()>
{
    let reg_addr = bank_addr_offset(reg, bank);
    let res = i2c.write(addr, &[reg_addr, write[0]]).await;

    if res.is_err() {
        Err(())
    } else {
        Ok(())
    }
}

pub async fn global_get_register(
    i2c: &mut I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    addr: u8,
    bank: Bank,
    reg: u8,
    read: &mut [u8; 1],
) -> 
    //I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    Result<(), ()>
{
    let reg_addr = bank_addr_offset(reg, bank);
    let res = i2c.write_read(addr, &[reg_addr], read).await;

    if res.is_err() {
        Err(())
    } else {
        Ok(())
    }
}

const fn bank_addr_offset(base: u8, bank: Bank) -> u8 {
    base
        + match bank {
            Bank::A => 0,
            Bank::B => 1,
        }
}

pub trait InputPin {
    async fn is_high(&mut self) -> Result<bool, ()>;
    async fn is_low(&mut self) -> Result<bool, ()>;
}

impl<I: PinId, C: InputConfiguration, const A: u8> InputPin for Pin<I, Input<C>, A> {
    async fn is_high(&mut self) -> Result<bool, ()> {
        self.registers.get(Registers::<I, A>::GPIO).await
    }

    async fn is_low(&mut self) -> Result<bool, ()> {
        Ok(!self.is_high().await?)
    }
}

pub trait PinMode {}

pub trait InputConfiguration {}

pub struct Input<C: InputConfiguration> {
    config: PhantomData<C>,
}

impl<C: InputConfiguration> PinMode for Input<C> {}

pub struct Floating;

impl InputConfiguration for Floating {}

pub struct PullUp;

impl InputConfiguration for PullUp {}

impl<I: PinId, const A: u8> Pin<I, Input<PullUp>, A> {
    /// Reconfigure the pin with the internal pull up disconnected.
    pub async fn into_floating_input(mut self) -> Result<Pin<I, Input<Floating>, A>, ()> {
        self.registers.set(Registers::<I, A>::GPPU, false).await?;
        Ok(Pin {
            id: self.id,
            mode: PhantomData,
            registers: self.registers,
        })
    }
}

impl<I: PinId, const A: u8> Pin<I, Input<Floating>, A> {
    /// Reconfigure the pin with the internal pull up connected.
    pub async fn into_pull_up_input(mut self) -> Result<Pin<I, Input<PullUp>, A>, ()> {
        self.registers.set(Registers::<I, A>::GPPU, true).await?;
        Ok(Pin {
            id: self.id,
            mode: PhantomData,
            registers: self.registers,
        })
    }
}

impl<I: InputPinId, const A: u8> Pin<I, Output, A> {
    /// Reconfigure the pin as an input, with the internal pull up disconnected.
    pub async fn into_floating_input(mut self) -> Result<Pin<I, Input<Floating>, A>, ()> {
        self.registers.set(Registers::<I, A>::GPPU, false).await?;
        self.registers.set(Registers::<I, A>::IODIR, true).await?;
        Ok(Pin {
            id: self.id,
            mode: PhantomData,
            registers: self.registers,
        })
    }

    /// Reconfigure the pin as an input, with the internall pull up connected.
    pub async fn into_pull_up_input(mut self) -> Result<Pin<I, Input<PullUp>, A>, ()> {
        self.registers.set(Registers::<I, A>::GPPU, true).await?;
        self.registers.set(Registers::<I, A>::IODIR, true).await?;
        Ok(Pin {
            id: self.id,
            mode: PhantomData,
            registers: self.registers,
        })
    }
}

pub struct Output;

impl PinMode for Output {}

pub trait OutputPin {
    async fn set_level(&mut self, level: bool) -> Result<(), ()>;
    async fn set_high(&mut self) -> Result<(), ()>;
    async fn set_low(&mut self) -> Result<(), ()>;
}

impl<I: PinId, const A: u8> OutputPin for Pin<I, Output, A> {
    async fn set_level(&mut self, level: bool) -> Result<(), ()> {
        self.registers.set(Registers::<I, A>::GPIO, level).await
    }

    async fn set_low(&mut self) -> Result<(), ()> {
        self.set_level(false).await
    }

    async fn set_high(&mut self) -> Result<(), ()> {
        self.set_level(true).await
    }
}

pub trait StatefulOutputPin {
    async fn is_set_high(&mut self) -> Result<bool, ()>;
    async fn is_set_low(&mut self) -> Result<bool, ()>;
}

impl<I: PinId, const A: u8> StatefulOutputPin for Pin<I, Output, A> {
    async fn is_set_high(&mut self) -> Result<bool, ()> {
        self.registers.get(Registers::<I, A>::OLAT).await
    }

    async fn is_set_low(&mut self) -> Result<bool, ()> {
        Ok(!self.is_set_high().await?)
    }
}

impl<I: PinId, C: InputConfiguration, const A: u8> Pin<I, Input<C>, A> {
    /// Reconfigure the pin as a push pull output.
    pub async fn into_push_pull_output(mut self) -> Result<Pin<I, Output, A>, ()> {
        self.registers.set(Registers::<I, A>::IODIR, false).await?;
        Ok(Pin {
            id: self.id,
            mode: PhantomData,
            registers: self.registers,
        })
    }
}

pub struct Pins<const A: u8> {
    pub a0: Pin<A0, Input<Floating>, A>,
    pub a1: Pin<A1, Input<Floating>, A>,
    pub a2: Pin<A2, Input<Floating>, A>,
    pub a3: Pin<A3, Input<Floating>, A>,
    pub a4: Pin<A4, Input<Floating>, A>,
    pub a5: Pin<A5, Input<Floating>, A>,
    pub a6: Pin<A6, Input<Floating>, A>,
    pub a7: Pin<A7, Output, A>,
    pub b0: Pin<B0, Input<Floating>, A>,
    pub b1: Pin<B1, Input<Floating>, A>,
    pub b2: Pin<B2, Input<Floating>, A>,
    pub b3: Pin<B3, Input<Floating>, A>,
    pub b4: Pin<B4, Input<Floating>, A>,
    pub b5: Pin<B5, Input<Floating>, A>,
    pub b6: Pin<B6, Input<Floating>, A>,
    pub b7: Pin<B7, Output, A>,
}

/// Bank A pin 0
pub struct A0;
/// Bank A pin 1
pub struct A1;
/// Bank A pin 2
pub struct A2;
/// Bank A pin 3
pub struct A3;
/// Bank A pin 4
pub struct A4;
/// Bank A pin 5
pub struct A5;
/// Bank A pin 6
pub struct A6;
/// Bank A pin 7
pub struct A7;

/// Bank B pin 0
pub struct B0;
/// Bank B pin 1
pub struct B1;
/// Bank B pin 2
pub struct B2;
/// Bank B pin 3
pub struct B3;
/// Bank B pin 4
pub struct B4;
/// Bank B pin 5
pub struct B5;
/// Bank B pin 6
pub struct B6;
/// Bank B pin 7
pub struct B7;

impl PinId for A0 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 0;
}
impl PinId for A1 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 1;
}
impl PinId for A2 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 2;
}
impl PinId for A3 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 3;
}
impl PinId for A4 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 4;
}
impl PinId for A5 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 5;
}
impl PinId for A6 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 6;
}
impl PinId for A7 {
    const BANK: Bank = Bank::A;
    const NUMBER: u8 = 7;
}

impl PinId for B0 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 0;
}
impl PinId for B1 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 1;
}
impl PinId for B2 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 2;
}
impl PinId for B3 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 3;
}
impl PinId for B4 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 4;
}
impl PinId for B5 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 5;
}
impl PinId for B6 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 6;
}
impl PinId for B7 {
    const BANK: Bank = Bank::B;
    const NUMBER: u8 = 7;
}

pub trait InputPinId: PinId {}

impl InputPinId for A0 {}
impl InputPinId for A1 {}
impl InputPinId for A2 {}
impl InputPinId for A3 {}
impl InputPinId for A4 {}
impl InputPinId for A5 {}
impl InputPinId for A6 {}

impl InputPinId for B0 {}
impl InputPinId for B1 {}
impl InputPinId for B2 {}
impl InputPinId for B3 {}
impl InputPinId for B4 {}
impl InputPinId for B5 {}
impl InputPinId for B6 {}

pub struct PinGroup<const N: usize, M: PinMode, const A: u8> {
    pins_a: Vec<u8, N>,
    pins_b: Vec<u8, N>,
    i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    _mode: PhantomData<M>,
}

impl<const N: usize, M: PinMode, const A: u8> PinGroup<N, M, A> {
    pub fn new(
        i2c: I2cDevice<'static, ThreadModeRawMutex, I2c<'static, Async, Master>>,
    ) -> Self {
        Self {
            pins_a: Vec::new(),
            pins_b: Vec::new(),
            i2c,
            _mode: PhantomData,
        }
    }

    pub fn add_pin<I: PinId>(&mut self, index: usize, pin: Pin<I, M, A>) -> Result<(), ()> {
        match I::BANK {
            Bank::A => {let _ = self.pins_a.insert(index, I::NUMBER);},
            Bank::B => {let _ = self.pins_b.insert(index, I::NUMBER);},
        }
        Ok(())
    }
}

impl<const N: usize, const A: u8> PinGroup<N, Output, A> {
    /** All pins in the same bank will be set in one i2c transaction. For multi-bank groups, pins in bank A will be set together first, followed by bank B.
     * Order of pins reltive to the array arg is set by order of insertion into the group
     */
    pub async fn set_all(&mut self, values: [bool; N]) -> Result<(), ()> {
        let mut a_reg = [0x00u8; 1];
        let mut b_reg = [0x00u8; 1];

        if !self.pins_a.is_empty() {
            global_get_register(&mut self.i2c, A, Bank::A, 0x12, &mut a_reg).await?;

            let mut i = 0;
            while i < N {
                if let Some(pin_number) = self.pins_a.get(i) {
                    if values[i] {
                        a_reg[0] |= 1 << *pin_number;
                    } else {
                        a_reg[0] &= !(1 << *pin_number);
                    }
                }
                i += 1;
            }

            global_set_register(&mut self.i2c, A, Bank::A, 0x12, &a_reg).await?;
        }

        if !self.pins_b.is_empty() {
            global_get_register(&mut self.i2c, A, Bank::B, 0x12, &mut b_reg).await?;

            let mut i = 0;
            while i < N {
                if let Some(pin_number) = self.pins_b.get(i) {
                    if values[i] {
                        b_reg[0] |= 1 << *pin_number;
                    } else {
                        b_reg[0] &= !(1 << *pin_number);
                    }
                }
                i += 1;
            }

            global_set_register(&mut self.i2c, A, Bank::B, 0x12, &b_reg).await?;
        }

        Ok(())
    }
}

impl<const N: usize, C: InputConfiguration, const A: u8> PinGroup<N, Input<C>, A> {
    pub async fn get_all(&mut self) -> Result<[bool; N], ()> {
        let mut a_reg = [0x00u8; 1];
        let mut b_reg = [0x00u8; 1];
        let mut values = [false; N];

        if !self.pins_a.is_empty() {
            global_get_register(&mut self.i2c, A, Bank::A, 0x12, &mut a_reg).await?;

            let mut i = 0;
            while i < N {
                if let Some(pin_number) = self.pins_a.get(i) {
                    values[i] = (a_reg[0] & (1 << *pin_number)) != 0;
                }
                i += 1;
            }
        }

        if !self.pins_b.is_empty() {
            global_get_register(&mut self.i2c, A, Bank::B, 0x12, &mut b_reg).await?;

            let mut i = 0;
            while i < N {
                if let Some(pin_number) = self.pins_b.get(i) {
                    values[i] = (b_reg[0] & (1 << *pin_number)) != 0;
                }
                i += 1;
            }
        }

        Ok(values)
    }
}