use cpal::traits::{DeviceTrait, HostTrait};

#[derive(Clone)]
pub struct AudioInfo {
    pub host_name: String,
    pub input_devices: Vec<String>,
    pub output_devices: Vec<String>,
    pub default_input: Option<String>,
    pub default_output: Option<String>,
}

impl AudioInfo {
    pub fn probe() -> Self {
        let host = cpal::default_host();
        let host_name = host.id().name().to_string();

        let input_devices: Vec<String> = host
            .input_devices()
            .map(|devs| {
                devs.map(|d| d.name().unwrap_or_else(|_| "?".into()))
                    .collect()
            })
            .unwrap_or_default();

        let output_devices: Vec<String> = host
            .output_devices()
            .map(|devs| {
                devs.map(|d| d.name().unwrap_or_else(|_| "?".into()))
                    .collect()
            })
            .unwrap_or_default();

        let default_input = host.default_input_device().and_then(|d| d.name().ok());
        let default_output = host.default_output_device().and_then(|d| d.name().ok());

        Self {
            host_name,
            input_devices,
            output_devices,
            default_input,
            default_output,
        }
    }
}
