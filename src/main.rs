#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use nb::block;
use stm32f1xx_hal::{pac, prelude::*, timer::{Channel, Timer}};
use rtt_target::{rtt_init_print, rprintln};

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    let mut rcc = dp.RCC.constrain();
    let mut afio = dp.AFIO.constrain(&mut rcc);

    let mut gpioa = dp.GPIOA.split(&mut rcc);
    let mut gpioc = dp.GPIOC.split(&mut rcc);
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // Servo-style PWM to BLDC ESC on PA8 (TIM1 CH1), 50 Hz
    let pin = gpioa.pa8.into_alternate_push_pull(&mut gpioa.crh);

    let mut pwm = dp.TIM1.pwm_hz(pin, &mut afio.mapr, 50.Hz(), &mut rcc);
    let max_duty = pwm.get_max_duty();

    // Servo range: 1ms–2ms within 20ms period (50 Hz)
    // 1ms = 5% duty (min throttle), 2ms = 10% duty (max throttle)
    // 10% power ≈ 1.1ms = 5.5% duty
    let duty = max_duty * 55 / 1000;

    rprintln!("PWM max_duty={}, 10% power duty={}", max_duty, duty);

    pwm.set_duty(Channel::C1, duty);
    pwm.enable(Channel::C1);

    // Heartbeat on PC13 LED
    let mut timer = Timer::syst(cp.SYST, &rcc.clocks).counter_hz();
    timer.start(2.Hz()).unwrap();

    loop {
        led.toggle();
        block!(timer.wait()).unwrap();
    }
}


