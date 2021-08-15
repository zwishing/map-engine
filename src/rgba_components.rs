use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};

use std::fmt;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RgbaComponents(pub f64, pub f64, pub f64, pub f64);

impl<'de> Deserialize<'de> for RgbaComponents {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RgbaComponentsVisitor;
        impl<'de> Visitor<'de> for RgbaComponentsVisitor {
            type Value = RgbaComponents;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                write!(formatter, "Invalid RgbaComponents")
            }

            fn visit_str<E>(self, _s: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(RgbaComponents(0.0, 0.0, 0.0, 0.0))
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
                    .ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let a = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(1, &self))?;
                Ok(RgbaComponents(r, g, b, a))
            }
        }
        deserializer.deserialize_struct("RgbaComponents", &[], RgbaComponentsVisitor)
    }
}
