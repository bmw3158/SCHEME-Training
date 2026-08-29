#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    info!("Hello World!");

    let mut led = Output::new(p.PA10, Level::High, Speed::Low);

    loop {
        info!("high");
        led.set_high();
        Timer::after_millis(250).await;

        info!("low");
        led.set_low();
        Timer::after_millis(250).await;
        info!("loopedf;lewkrhg;psgfjhliuierhjhw;kekfjbw;odifbwlidoigfujqelkhfhbw;eojubfwl;oeifhsdlifiuhfw;kdkjhgsw;eskhbfbg;doeofjbflwkerhgwkjejhbfosweibrflwsosidhfqwjehbfswo;ejbeqlekrjg;kqwjbebfg;psodjfljadnvbns;'opdjf ,sdkfkijva,msbvfbv;'pcojgas,nenefj
        d;f;kfba,jwjjfdj;lsdn f laskdhgf,snndb fdas'pdovbj,sabd a'POGJBS,JEHEB'[edovj,sjjdehedbfa'pdknas,jsfdb'psfkgbnb,abbf'sidjglkasb b f;lasifijbj.k,abasba d;aldihjfblj QHJWJDBFS'LDKBFA,SJFHJJSLDLKBF,MADJHJ;LAKJWSVF;LSLIHG;KJKSB");
    }
}