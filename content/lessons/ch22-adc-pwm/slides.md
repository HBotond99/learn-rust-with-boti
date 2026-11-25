# The ESP32-C3 ADC

The C3 has a **12-bit SAR ADC** (raw values 0–4095), shared between two units:

| unit | SuperMini pins | use it? |
|---|---|---|
| **ADC1** | GPIO0–GPIO4 (labelled A0–A4 on some boards) | **yes**: this is your analog input |
| ADC2 | GPIO5 | avoid: Wi-Fi uses ADC2, and Espressif's errata say ADC2 on the C3 is unreliable for one-shot reads |

The ADC measures against an internal ~1.1 V reference. To read larger voltages, the input passes through a switchable **attenuator** first. Here's a 0–2500 mV range (11 dB) quantised: start at 4 bits, then slide up to the C3's 12 and watch the steps shrink to ~0.6 mV:

```visual
{ "type": "adc", "bits": 4, "vref": 2500 }
```

```why
A SAR ADC is a binary search with a comparator and a capacitor DAC: one bit per clock, MSB first. That's why it's fast and cheap, and also why its errors (DAC capacitor mismatch, reference spread between chips) show up as **gain error and nonlinearity**, not just noise.
```

```book
Not in the book. References: [esp-hal ADC docs](https://docs.espressif.com/projects/rust/esp-hal/latest/esp32c3/esp_hal/analog/adc/index.html) · ESP32-C3 Technical Reference Manual, chapter "On-Chip Sensors and Analog Signal Processing"
```

---

# Attenuation, nonlinearity, calibration

| attenuation | recommended input range (C3 datasheet) |
|---|---|
| 0 dB | 0 – ~750 mV |
| 2.5 dB | 0 – ~1050 mV |
| 6 dB | 0 – ~1300 mV |
| 11 dB | 0 – ~2500 mV |

Above ~2.5 V the 11 dB curve flattens and then saturates at 4095, so a 3.3 V potentiometer reads its top ~25 % as "full". **Use a voltage divider** if you need the whole 0–3.3 V.

Even inside the range, `raw × 2500 / 4095` can be off by tens of millivolts, and the error differs from chip to chip. Two fixes:

1. **Factory calibration.** Espressif burns per-chip calibration data into eFuses. esp-hal can apply it (`AdcCalCurve`, `AdcCalLine`, `AdcCalBasic`).
2. **Your own table.** Apply known voltages, note the raw readings, and **interpolate linearly** between the points. This also corrects your divider resistors and the source impedance.

```eng
Same method as calibrating a load cell or a thermistor: a lookup table of measured points + piecewise-linear interpolation. Monotonic, cheap in integer maths, and the error between points falls with the square of the spacing.
```

---

# Reading the ADC with esp-hal

```rust
use esp_hal::analog::adc::{Adc, AdcConfig, Attenuation};

let peripherals = esp_hal::init(esp_hal::Config::default());

let mut adc1_config = AdcConfig::new();
let mut pot_pin = adc1_config.enable_pin(peripherals.GPIO2, Attenuation::_11dB);
// with factory calibration instead:
// let mut pot_pin = adc1_config
//     .enable_pin_with_cal::<_, AdcCalCurve<ADC1>>(peripherals.GPIO2, Attenuation::_11dB);
let mut adc1 = Adc::new(peripherals.ADC1, adc1_config);

loop {
    let raw: u16 = nb::block!(adc1.read_oneshot(&mut pot_pin)).unwrap();
    let mv = raw_to_millivolts(raw, &CAL_TABLE);   // your function from the task
    // ...
}
```

**Version note:** in esp-hal 1.0 the ADC and LEDC drivers are behind the **`unstable`** feature, so their API can still change in a minor release. `read_oneshot` returns `nb::Result` ("would block" until the conversion is done), hence `nb::block!`. Check the docs for the exact esp-hal version in your `Cargo.toml`.

GPIO2 is a strapping pin. A potentiometer wiper is fine there, but pick GPIO0/1/3/4 if anything could hold it low at reset.

---

# Noise: oversample, then filter

A potentiometer read every 10 ms jitters by a few counts: thermal noise, supply ripple, and the motor switching next to it. Two cheap fixes:

- **Oversampling:** average N reads per sample. Noise falls by √N.
- **Exponential moving average (EMA):** a first-order IIR low-pass filter.

```rust
y += alpha * (x - y);     // alpha in (0, 1]: small = smooth but slow
```

For small `alpha`, the cutoff is roughly `fc ≈ alpha / (2π·Ts)`. At `Ts = 10 ms` and `alpha = 0.1`, that's ~1.6 Hz: smooth enough for a knob, still responsive to a hand.

```eng
It's the discrete version of an RC low-pass: `alpha = Ts / (RC + Ts)`. One multiply-add per sample and one `f32` of state, so it's cheap even with the C3's software floating point. Use fixed-point (`y += (x - y) >> 3`) if you need it faster.
```

---

# PWM with LEDC: frequency vs. resolution

The C3's **LEDC** peripheral ("LED control", but it drives anything) counts a timer up to `2^bits` and flips the output when the count passes the duty value:

`f_pwm = f_clk / (2^bits · divider)`, with `divider ≥ 1`

With the 80 MHz APB clock, the frequency limits the resolution:

| PWM frequency | max duty bits | duty steps |
|---|---|---|
| 1 kHz | 14 (LEDC maximum on the C3) | 16 384 |
| 5 kHz | 14 | 16 384 |
| 20 kHz | 11 | 2 048 |
| 40 kHz | 10 | 1 024 |
| 1 MHz | 6 | 64 |

```why
For motors, pick **≥ 20 kHz**: below that, the windings sing audibly. 11 bits (0.05 % per step) is still far finer than any brushed motor needs. For an LED, 1–5 kHz with 13–14 bits gives smooth dimming at very low brightness, where the eye is most sensitive.
```

---

# LEDC with esp-hal

```rust
use esp_hal::ledc::{channel, timer, LSGlobalClkSource, Ledc, LowSpeed};
use esp_hal::time::Rate;

let mut ledc = Ledc::new(peripherals.LEDC);
ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

let mut lstimer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
lstimer0.configure(timer::config::Config {
    duty: timer::config::Duty::Duty11Bit,          // must fit: see the table
    clock_source: timer::LSClockSource::APBClk,
    frequency: Rate::from_khz(20),
}).unwrap();                                       // Err if bits × freq doesn't fit

let mut motor_pwm = ledc.channel(channel::Number::Channel0, peripherals.GPIO4);
motor_pwm.configure(channel::config::Config {
    timer: &lstimer0,
    duty_pct: 0,
    pin_config: channel::config::PinConfig::PushPull,
}).unwrap();

motor_pwm.set_duty(35).unwrap();           // whole percent
// motor_pwm.set_duty_hw(duty_counts(35.4, 11));   // raw counts, finer steps
```

(esp-hal 1.0, `unstable` feature. Names like `Duty11Bit` and `Rate::from_khz` have changed before; follow your version's docs.)

---

# Driving a DC motor safely

A GPIO pin can source only a few tens of mA at 3.3 V. A small motor takes 0.2–2 A and produces voltage spikes when switched. **Never connect a motor to a pin directly.**

| driver | direction | notes |
|---|---|---|
| logic-level N-MOSFET, low side (e.g. AO3400, IRLZ44N is marginal at 3.3 V) | one way | ~100 Ω gate resistor, 10 kΩ gate pull-down, **flyback diode across the motor** |
| H-bridge IC (DRV8833, TB6612FNG) | both ways | two PWM inputs per motor, built-in protection, brake/coast modes |

- **Common ground** between the ESP32 and the motor supply, but route the motor current so it doesn't flow through the ESP32's ground.
- A 100 µF + 100 nF capacitor across the motor supply, and ideally a 100 nF capacitor across the motor terminals.
- Check the MOSFET's R_DS(on) **at V_GS = 2.5–3.3 V**, not at 10 V.

```eng
The flyback diode is there because the motor's inductance keeps the current flowing when the MOSFET opens: `V = L·di/dt` would otherwise spike to hundreds of volts and kill the transistor. It's the same physics as a relay coil or a solenoid valve in an infusion pump.
```

---

# Closing the loop: knob → speed

```visual
{ "type": "controlloop", "title": "Potentiometer-controlled motor speed", "setpoint": "pot (rpm)", "controller": "PI → LEDC", "plant": "motor", "sensor": "encoder" }
```

```rust
loop {                                             // every 10 ms
    let raw = nb::block!(adc1.read_oneshot(&mut pot_pin)).unwrap();
    let setpoint = pot_filter.update(raw_to_millivolts(raw, &CAL) as f32);
    let rpm = encoder.rpm();                       // speed feedback
    let duty = pi.update(setpoint, rpm, 0.01);     // 0..=100 %
    motor_pwm.set_duty_hw(duty_counts(duty, 11)).unwrap();
}
```

The **PI** controller: the P term reacts to the error now, and the I term removes steady-state error (friction, load). Since the duty can't go past 100 %, add **anti-windup**: while the output is clamped, stop integrating in the direction that pushes it further into the limit. Otherwise the integral keeps growing during saturation, and the motor overshoots for seconds once the setpoint becomes reachable again.

---

# Recap

- ESP32-C3: 12-bit SAR ADC; use **ADC1 (GPIO0–4)**; 11 dB attenuation ≈ 0–2.5 V; divide down larger signals.
- The raw → mV curve is nonlinear and chip-specific: calibrate (eFuse data or your own table + linear interpolation).
- Smooth pot readings with an EMA, `y += α(x − y)`, a first-order low-pass.
- LEDC: `f = 80 MHz / (2^bits · div)`, max 14 bits; 20 kHz → 11 bits for silent motors.
- Motors go through a MOSFET/H-bridge with a flyback diode; PI with anti-windup closes the speed loop.

**Task:** write the calibration interpolation, the LEDC resolution and duty maths, an EMA, and a PI controller with anti-windup. The tests run them against a simulated motor and plot speed, setpoint and duty.
