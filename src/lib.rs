#![allow(non_snake_case)]
/**
    AS OF RIGHT NOW, EVERYTHING BELOW IS JUST THE BOILERPLATE CODE FROM THE
    XPLM CRATE'S README!!!!!! (https://crates.io/crates/xplm)
*/
extern crate xplm;

use xplm::plugin::{Plugin, PluginInfo};
use xplm::{debugln, xplane_plugin};

struct N1CalculatorPlugin;

impl Plugin for N1CalculatorPlugin {
    type Error = std::convert::Infallible;

    fn start() -> Result<Self, Self::Error> {
        // The following message should be visible in the developer console and the Log.txt file
        debugln!("Hello, World! From the Minimal Rust Plugin");
        Ok(N1CalculatorPlugin)
    }

    fn info(&self) -> PluginInfo {
        PluginInfo {
            name: String::from("Minimal Rust Plugin"),
            signature: String::from("org.slimit75.N1CalculatorPlugin"),
            description: String::from("A plugin written in Rust"),
        }
    }
}

xplane_plugin!(N1CalculatorPlugin);