//! AntMan Core Runtime
//! 
//! Secure microVM management runtime for cloud-native workloads.

pub mod vmm;

/// AntMan core version information
pub fn version() -> String {
    "antman-core 0.1.0".to_string()
}

/// Initialize the AntMan runtime
pub fn init() -> anyhow::Result<()> {
    log::info!("Initializing AntMan runtime");
    Ok(())
}
