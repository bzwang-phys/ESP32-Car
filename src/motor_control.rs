//! Motor Control Module for ESP32-Car
//!
//! This module provides motor and LED control functionality using GPIO pins.

use esp_idf_svc::hal::gpio::{Gpio2, Gpio4, Gpio13, Gpio14, Gpio15, Output, PinDriver};
use anyhow::Result;
use log::info;

/// GPIO Pin Definitions for ESP32-CAR AI-Thinker
/// - GPIO 2:  Left Backward
/// - GPIO 14: Left Forward
/// - GPIO 15: Right Backward
/// - GPIO 13: Right Forward
/// - GPIO 4:  LED Light (Flash)

pub struct MotorControl<'a> {
    left_backward: PinDriver<'a, Gpio2, Output>,
    left_forward: PinDriver<'a, Gpio14, Output>,
    right_backward: PinDriver<'a, Gpio15, Output>,
    right_forward: PinDriver<'a, Gpio13, Output>,
    led: PinDriver<'a, Gpio4, Output>,
}

impl<'a> MotorControl<'a> {
    /// Create a new MotorControl instance with the given GPIO pins
    pub fn new(
        gpio2: Gpio2,
        gpio14: Gpio14,
        gpio15: Gpio15,
        gpio13: Gpio13,
        gpio4: Gpio4,
    ) -> Result<Self> {
        let mut left_backward = PinDriver::output(gpio2)?;
        let mut left_forward = PinDriver::output(gpio14)?;
        let mut right_backward = PinDriver::output(gpio15)?;
        let mut right_forward = PinDriver::output(gpio13)?;
        let mut led = PinDriver::output(gpio4)?;

        // Initialize all pins to LOW
        left_backward.set_low()?;
        left_forward.set_low()?;
        right_backward.set_low()?;
        right_forward.set_low()?;
        led.set_low()?;

        info!("Motor control initialized");

        Ok(Self {
            left_backward,
            left_forward,
            right_backward,
            right_forward,
            led,
        })
    }

    /// Control individual wheel actions
    /// Parameters represent: left_forward, left_backward, right_forward, right_backward
    pub fn wheel_act(&mut self, lf: bool, lb: bool, rf: bool, rb: bool) -> Result<()> {
        if lf { self.left_forward.set_high()?; } else { self.left_forward.set_low()?; }
        if lb { self.left_backward.set_high()?; } else { self.left_backward.set_low()?; }
        if rf { self.right_forward.set_high()?; } else { self.right_forward.set_low()?; }
        if rb { self.right_backward.set_high()?; } else { self.right_backward.set_low()?; }
        Ok(())
    }

    /// Move the car forward
    pub fn go_forward(&mut self) -> Result<()> {
        self.wheel_act(true, false, true, false)?;
        info!("Go Forward");
        Ok(())
    }

    /// Move the car backward
    pub fn go_backward(&mut self) -> Result<()> {
        self.wheel_act(false, true, false, true)?;
        info!("Go Backward");
        Ok(())
    }

    /// Turn the car left
    pub fn turn_left(&mut self) -> Result<()> {
        self.wheel_act(true, false, false, true)?;
        info!("Turn Left");
        Ok(())
    }

    /// Turn the car right
    pub fn turn_right(&mut self) -> Result<()> {
        self.wheel_act(false, true, true, false)?;
        info!("Turn Right");
        Ok(())
    }

    /// Stop all motors
    pub fn stop(&mut self) -> Result<()> {
        self.wheel_act(false, false, false, false)?;
        info!("Stop");
        Ok(())
    }

    /// Turn on the LED
    pub fn led_on(&mut self) -> Result<()> {
        self.led.set_high()?;
        info!("LED ON");
        Ok(())
    }

    /// Turn off the LED
    pub fn led_off(&mut self) -> Result<()> {
        self.led.set_low()?;
        info!("LED OFF");
        Ok(())
    }
}

/// Motor command enum for HTTP server integration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MotorCommand {
    Forward,
    Backward,
    Left,
    Right,
    Stop,
    LedOn,
    LedOff,
}

impl MotorCommand {
    /// Parse a command string into a MotorCommand
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "go" | "forward" => Some(Self::Forward),
            "back" | "backward" => Some(Self::Backward),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "stop" => Some(Self::Stop),
            "ledon" => Some(Self::LedOn),
            "ledoff" => Some(Self::LedOff),
            _ => None,
        }
    }
}
