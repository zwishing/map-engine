use serde::de::{self, Deserializer, SeqAccess, Unexpected, Visitor};
use serde::{Deserialize, Serialize};

use std::fmt;
use std::num::ParseIntError;

#[derive(Clone, Debug, PartialEq, Serialize)]

pub struct RgbaComponents(pub f64, pub f64, pub f64, pub f64);

impl RgbaComponents {
    pub fn from_str(s: &str) -> Result<Self, ParseIntError> {
        let mut chars = s.chars();
        chars.next();
        let decoded = decode_hex(chars.as_str())?;

        if decoded.len() != 4 {
            panic!("plop");
        }

        Ok(RgbaComponents(
            (decoded[0] as f64) / 255.0,
            (decoded[1] as f64) / 255.0,
            (decoded[2] as f64) / 255.0,
            (decoded[3] as f64) / 255.0,
        ))
    }
}

impl<'de> Deserialize<'de> for RgbaComponents {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RgbaComponentsVisitor;
        impl<'de> Visitor<'de> for RgbaComponentsVisitor {
            type Value = RgbaComponents;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                write!(formatter, "RgbaComponents")
            }

            fn visit_str<E>(self, s: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                match RgbaComponents::from_str(s) {
                    Ok(c) => Ok(c),
                    Err(_) => Err(de::Error::invalid_value(Unexpected::Str(s), &self)),
                }
            }

            fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
            where
                V: SeqAccess<'de>,
            {
                let r = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let g = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let b = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(2, &self))?;
                let a = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(3, &self))?;
                Ok(RgbaComponents(r, g, b, a))
            }
        }
        deserializer.deserialize_struct("RgbaComponents", &[], RgbaComponentsVisitor)
    }
}

pub(crate) fn decode_hex(s: &str) -> Result<Vec<u8>, ParseIntError> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
        .collect()
}
