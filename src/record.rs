//! Record struct of air quality metrics to be stores in both the
//! RAM and Flash ring buffers.
#![allow(unused)]

#[repr(C)]
struct Record {
    co2: u16,
    pm25: u16,
    pm10: u16,
    temperature: u16,
    humidity: u16,
    voc: u16,
}

impl Record {
    pub fn new(co2: u16, pm25: u16, pm10: u16, temperature: u16, humidity: u16, voc: u16) -> Self {
        Self {
            co2,
            pm25,
            pm10,
            temperature,
            humidity,
            voc,
        }
    }

    // TODO: value range clamping?
    pub fn from_bytes(bytes: &[u8; 12]) -> Self {
        let (fields, _) = bytes.as_chunks::<2>();
        Self {
            co2: u16::from_le_bytes(fields[0]),
            pm25: u16::from_le_bytes(fields[1]),
            pm10: u16::from_le_bytes(fields[2]),
            temperature: u16::from_le_bytes(fields[3]),
            humidity: u16::from_le_bytes(fields[4]),
            voc: u16::from_le_bytes(fields[5]),
        }
    }
}
