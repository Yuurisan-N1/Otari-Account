use serde::{Deserialize, Serialize};

use crate::support::consts::net::{
    DEVICE_AGENT, DEVICE_BRANDS, DEVICE_LANGUAGE, DEVICE_MOBILE, DEVICE_PLATFORM,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub agent: String,
    pub brands: String,
    pub platform: String,
    pub language: String,
    pub mobile: String,
}

impl Device {
    pub fn plain() -> Device {
        Device {
            agent: DEVICE_AGENT.to_string(),
            brands: DEVICE_BRANDS.to_string(),
            platform: DEVICE_PLATFORM.to_string(),
            language: DEVICE_LANGUAGE.to_string(),
            mobile: DEVICE_MOBILE.to_string(),
        }
    }
}

impl Default for Device {
    fn default() -> Self {
        Device::plain()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_device_carries_every_header() {
        let device = Device::plain();
        assert!(device.agent.contains("Mozilla"));
        assert!(device.brands.contains("Chromium"));
        assert_eq!(device.platform, "\"Windows\"");
        assert_eq!(device.mobile, "?0");
    }

    #[test]
    fn the_device_round_trips_through_json() {
        let text = serde_json::to_string(&Device::plain()).unwrap();
        let back: Device = serde_json::from_str(&text).unwrap();
        assert_eq!(back.agent, Device::plain().agent);
    }
}
