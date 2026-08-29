use embassy_stm32::{Peri, can::{self, Instance, RxPin, TxPin}, peripherals::{PA0, PD0}, usart};
use scheme_firmware::resources::{Slot0Resources, Slot1Resources, Slot2Resources, Slot3Resources, AnalogSlotResources};
use static_cell::StaticCell;



pub mod shutdown;
pub mod silk;
pub mod alpha;

pub enum Slot {
    Slot0(Slot0Resources),
    Slot1(Slot1Resources),
    AnalogSlot(AnalogSlotResources),
    Slot2(Slot2Resources),
    Slot3(Slot3Resources),
}