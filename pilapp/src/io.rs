use rppal::gpio::{Gpio, InputPin, OutputPin};
use std::fmt;

#[derive(Debug)]
pub enum IoError {
    Gpio(rppal::gpio::Error),
    AnalogUnsupported,
    WrongDirection(String),
    TypeMismatch {
        name: String,
        expected: &'static str,
    },
    LengthMismatch {
        expected: usize,
        got: usize,
    },
}

impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IoError::Gpio(e) => write!(f, "gpio error: {e}"),
            IoError::AnalogUnsupported => write!(f, "analog I/O not implemented (needs SPI ADC)"),
            IoError::WrongDirection(n) => write!(f, "peripheral '{n}' used in the wrong direction"),
            IoError::TypeMismatch { name, expected } => {
                write!(f, "peripheral '{name}' expects a {expected} value")
            }
            IoError::LengthMismatch { expected, got } => {
                write!(f, "expected {expected} values, got {got}")
            }
        }
    }
}

impl std::error::Error for IoError {}

impl From<rppal::gpio::Error> for IoError {
    fn from(e: rppal::gpio::Error) -> Self {
        IoError::Gpio(e)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum IoValue {
    Digital(bool),
    Analog(f64),
}

enum Pin {
    Input(InputPin),
    Output(OutputPin),
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Input(IoValue),
    Output(IoValue),
}

struct Peripheral {
    name: String,
    pin: Pin,
}

impl Peripheral {
    fn new(name: String, pin: u8, mode: Mode) -> Result<Self, IoError> {
        let pin = match mode {
            Mode::Input(IoValue::Digital(_)) => Pin::Input(Gpio::new()?.get(pin)?.into_input()),
            Mode::Output(IoValue::Digital(initial)) => {
                let mut p = Gpio::new()?.get(pin)?.into_output();
                if initial {
                    p.set_high();
                } else {
                    p.set_low();
                }
                Pin::Output(p)
            }
            Mode::Input(IoValue::Analog(_)) | Mode::Output(IoValue::Analog(_)) => {
                return Err(IoError::AnalogUnsupported)
            }
        };
        Ok(Peripheral { name, pin })
    }

    fn read(&mut self) -> Result<IoValue, IoError> {
        match (&self.pin) {
            Pin::Input(p) => Ok(IoValue::Digital(p.is_high())),
            _ => Err(IoError::WrongDirection(self.name.clone())),
        }
    }

    fn write(&mut self, value: IoValue) -> Result<(), IoError> {
        match (&mut self.pin, value) {
            (Pin::Output(p), IoValue::Digital(level)) => {
                if level {
                    p.set_high();
                } else {
                    p.set_low();
                }
                Ok(())
            }
            //copout since we don't have spi yet but I wanted to build this
            (Pin::Output(_), _) => Err(IoError::TypeMismatch {
                name: self.name.clone(),
                expected: "digital",
            }),
            _ => Err(IoError::WrongDirection(self.name.clone())),
        }
    }
}
pub struct InputBlock {
    inputs: Vec<Peripheral>,
}

impl InputBlock {
    pub fn new(list: Vec<(String, u8, IoValue)>) -> Result<Self, IoError> {
        let inputs = list
            .into_iter()
            .map(|(name, pin, kind)| Peripheral::new(name, pin, Mode::Input(kind)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(InputBlock { inputs })
    }

    pub fn len(&self) -> usize {
        self.inputs.len()
    }
    // this is in case we need to read outside of the task, but I don't see why we would
    pub fn read(&mut self, index: usize) -> Option<Result<IoValue, IoError>> {
        self.inputs.get_mut(index).map(Peripheral::read)
    }

    pub fn read_into(&mut self, buf: &mut [IoValue]) -> Result<(), IoError> {
        if buf.len() != self.inputs.len() {
            return Err(IoError::LengthMismatch {
                expected: self.inputs.len(),
                got: buf.len(),
            });
        }
        for (p, slot) in self.inputs.iter_mut().zip(buf.iter_mut()) {
            *slot = p.read()?;
        }
        Ok(())
    }
    // mostly exists as a reminder that collect is a nice language feature
    pub fn read_all(&mut self) -> Result<Vec<IoValue>, IoError> {
        self.inputs.iter_mut().map(Peripheral::read).collect()
    }
}

pub struct OutputBlock {
    outputs: Vec<Peripheral>,
}

impl OutputBlock {
    pub fn new(list: Vec<(String, u8, IoValue)>) -> Result<Self, IoError> {
        let outputs = list
            .into_iter()
            .map(|(name, pin, init)| Peripheral::new(name, pin, Mode::Output(init)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(OutputBlock { outputs })
    }

    pub fn len(&self) -> usize {
        self.outputs.len()
    }

    pub fn write(&mut self, index: usize, value: IoValue) -> Option<Result<(), IoError>> {
        self.outputs.get_mut(index).map(|p| p.write(value))
    }

    pub fn write_all(&mut self, values: &[IoValue]) -> Result<(), IoError> {
        if values.len() != self.outputs.len() {
            return Err(IoError::LengthMismatch {
                expected: self.outputs.len(),
                got: values.len(),
            });
        }
        for (p, v) in self.outputs.iter_mut().zip(values) {
            p.write(*v)?;
        }
        Ok(())
    }
}
