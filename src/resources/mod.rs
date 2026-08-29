use assign_resources::assign_resources;
use embassy_stm32::{Peri, peripherals};

assign_resources! {

    slot0 : Slot0Resources {
        i2c : I2C1,
        i2c_sda : PB7,
        i2c_scl : PB8,
        gpio0 : PC11,
        gpio1 : PC12,
        gpio2 : PD2,
        gpio3 : PD3,
        gpio4 : PD4,
        gpio5 : PD5,
        gpio6 : PG9,
        gpio7 : PG10,
        gpio8 : PG12,
        gpio9 : PG13,
        gpio10 : PG14,
        gpio11 : PG15,
        gpio12 : PD1,//FDCAN1 TX
        gpio13 : PD0,//FDCAN1 RX
        gpio14 : PB6,//FDCAN2 TX
        gpio15 : PB5,//FDCAN2 RX
        detect : PB9,
    }

    slot1 : Slot1Resources {
        i2c : I2C2,
        i2c_sda : PF0,
        i2c_scl : PF1,
        gpio0 : PE0,
        gpio1 : PE1,
        gpio2 : PE2,
        gpio3 : PE3,
        gpio4 : PE4,
        gpio5 : PE5,
        gpio6 : PE6,
        gpio7 : PF2,
        gpio8 : PF3,
        gpio9 : PF4,
        gpio10 : PF5,
        gpio11 : PF6,
        gpio12 : PF7,
        gpio13 : PF8,
        gpio14 : PF9,
        gpio15 : PF10,
        detect : PC13
    }

    analog : AnalogSlotResources {
        i2c : I2C3,
        i2c_sda: PF15,
        i2c_scl: PF14,
        adc0: PC0,
        adc1: PC1,
        adc2: PC2,
        adc3: PC3,
        adc4: PA0,
        adc5: PA1,
        adc6: PA2,
        adc7: PA3,
        adc8: PA6,
        adc9: PA7,
        adc10: PC4,
        adc11: PC5,
        adc12: PB0,
        adc13: PB1,
        dac0: PA4,
        dac1: PA5,
        detect: PB2
    }

    slot2 : Slot2Resources {
        i2c : I2C4,
        i2c_sda : PD13,
        i2c_scl : PD12,
        gpio0 : PF11,
        gpio1 : PF12,
        gpio2 : PF13,
        gpio3 : PG0,
        gpio4 : PG1,
        gpio5 : PE7,
        gpio6 : PE8,
        gpio7 : PE9,
        gpio8 : PE10,
        gpio9 : PE11,
        gpio10 : PE12,
        gpio11 : PE13,
        gpio12 : PE14,
        gpio13 : PE15,
        gpio14 : PB10,
        gpio15 : PB11,
        detect : PD9,
    }

    slot3 : Slot3Resources {
       // i2c : I2C4,
        i2c_sda : PC9,
        i2c_scl : PA8,
        gpio0 : PD10,
        gpio1 : PD11,
        gpio2 : PD14,
        gpio3 : PD15,
        gpio4 : PG2,
        gpio5 : PG3,
        gpio6 : PG4,
        gpio7 : PG5,
        gpio8 : PG6,
        gpio9 : PG7,
        gpio10 : PG8,
        gpio11 : PC6,
        gpio12 : PA12,//FDCAN1 TX
        gpio13 : PA11,//FDCAN1 RX
        gpio14 : PB13,//FDCAN2 TX
        gpio15 : PB12,//FDCAN2 RX
        detect : PC7
    }

    mainboard : MainboardResources {
        user_button : PA15,
        user_led : PC10,
        fault_led : PA10,
        detect_5v : PA9,
        detect_12v : PC8
    }

    sdmmc : SdmmcResources {
        sdmmc : SDMMC1,
        detect : PD8,
        cmd : PD7,
        clk : PD6,
        d0 : PB14,
        d1 : PB15,
        d2 : PG11,
        d3 : PB4
    }

    // shutdown: ShutdownCardResources {
    //     imd_detect : PD2,
    //     bms_detect : PD3,
    //     bms_ok : PG15,
    //     imd_ok : PG14,
    //     discharge_control : PD4,
    //     precharge_control : PD5,
    //     air_control : PG9,
    //     start_key : PG12,
    //     standby : PC11
    // }
    
    // digital_in: DigitalInputResources {
    //     ready_to_drive_button: PA2,
    //     interlock_sense: PF1,
    //     all_ok: PF0
    // }

    // break_sen: BreakSensorResources {
    //     ot: PA0
    // },

    // can1: Can1Resources {
    //     rx: PD0,
    //     tx: PD1,
    // }

    // can2: Can2Resources {
    //     rx: PB5,
    //     tx: PB6
    // }

    // motor_bench: MotorBenchResources {
    //     air: PG8,
    //     precharge: PC6,
    //     discharge: PG7
    // }
    
}