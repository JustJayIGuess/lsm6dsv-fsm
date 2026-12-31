use std::fmt::Display;

use lsm6dsv_registers::EmbeddedRegisterAddress::PAGE_VALUE;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fsm::FsmProgram;

mod hex_u8 {
    use serde::{self, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(val: &u8, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("0x{:02x}", val))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<u8, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        u8::from_str_radix(s.trim_start_matches("0x"), 16).map_err(serde::de::Error::custom)
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Root {
    #[serde(rename = "json_format")]
    pub json_format: JsonFormat,
    pub application: Application,
    pub sensors: Vec<Sensor>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonFormat {
    #[serde(rename = "type")]
    pub type_field: String,
    pub version: String,
}

impl Default for JsonFormat {
    fn default() -> Self {
        Self {
            type_field: "reg_config".into(),
            version: "2.0".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Application {
    pub name: String,
    pub version: String,
}

impl Default for Application {
    fn default() -> Self {
        Self {
            name: "lsm6dsv-fsm".into(),
            version: "0.2.0".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FsmName(pub Vec<String>);
impl Default for FsmName {
    fn default() -> Self {
        Self(vec!["LSM6DSV".into()])
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    pub name: FsmName,
    pub configuration: Vec<Configuration>,
    pub outputs: Vec<Output>,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConfigType {
    Read,
    #[default]
    Write,
    Delay,
    PollSet,
    PollReset,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigAddress(#[serde(with = "hex_u8")] pub u8);

impl Display for ConfigAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:02x}", self.0)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigData(#[serde(with = "hex_u8")] pub u8);

impl Display for ConfigData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:02x}", self.0)
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {
    #[serde(rename = "type")]
    pub type_field: ConfigType,
    pub address: ConfigAddress,
    pub data: ConfigData,
    // pub comment: String, // Comment is left out on ST examples
}

impl Configuration {
    pub fn write(addr: u8, data: u8) -> Self {
        Self {
            address: ConfigAddress(addr),
            data: ConfigData(data),
            ..Default::default()
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub name: String,
    pub core: String,
    #[serde(rename = "type")]
    pub type_field: String,
    pub len: String,
    #[serde(rename = "reg_addr")]
    pub reg_addr: String,
    #[serde(rename = "reg_name")]
    pub reg_name: String,
    pub results: Vec<Value>,
}

impl Output {
    pub fn from_fsm(index: usize) -> Self {
        assert!((1..=8).contains(&index));
        Self {
            name: format!("FSM{index}"),
            core: "FSM".into(),
            type_field: "uint8_t".into(),
            len: "1".into(),
            reg_addr: format!("0x{:02X}", 0x4B + index),
            reg_name: format!("FSM_OUTS{index}"),
            results: vec![],
        }
    }
}

impl FsmProgram {
    /// Convert this program into a vector of configuration structs to be
    /// serialised into json.
    pub(crate) fn configs(&self) -> Vec<Configuration> {
        let mut configs = Vec::new();
        for byte in &self.bytes {
            configs.push(Configuration::write(PAGE_VALUE.into(), *byte));
        }
        configs
    }
}
