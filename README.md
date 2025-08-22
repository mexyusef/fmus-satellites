# FMUS-Satellites

A comprehensive Rust library for modeling, tracking, analyzing, and simulating military and dual-use satellites.

[![Crates.io](https://img.shields.io/crates/v/fmus-satellites.svg)](https://crates.io/crates/fmus-satellites)
[![Documentation](https://docs.rs/fmus-satellites/badge.svg)](https://docs.rs/fmus-satellites)
[![Build Status](https://github.com/mexyusef/fmus-satellites/workflows/CI/badge.svg)](https://github.com/mexyusef/fmus-satellites/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Current Status

This project is under active development.

What have been implemented so far:

- ✅ Core data models (Satellite, Orbit, Payload, etc.)
- ✅ Basic orbital mechanics
- ✅ Configuration management
- ✅ Error handling framework
- ✅ Example application

## Basic Usage

Here's a simple example that demonstrates creating and displaying a satellite:

```rust
use fmus_satellites::core::models::{
    Satellite, Orbit, Country, Operator, Role, SensorType, 
    Payload, LaunchVehicle, LaunchSite, LaunchHistory
};
use chrono::NaiveDate;

fn main() {
    // Create a satellite
    let mut satellite = Satellite::new("usa-224", "USA-224")
        .with_code("KH-12")
        .with_country(Country::UnitedStates)
        .with_operator(Operator::NRO)
        .with_orbit(Orbit::leo(250.0, 500.0, 97.2));

    // Add roles
    satellite.add_role(Role::Imaging);
    satellite.add_role(Role::SIGINT);
    satellite.add_role(Role::Surveillance(vec!["Optical".to_string(), 
                                               "Infrared".to_string(), 
                                               "Hyperspectral".to_string()]));

    // Add launch information
    let date = NaiveDate::from_ymd_opt(2025, 5, 2).unwrap();
    let mut launch_history = LaunchHistory::new(date);
    launch_history.set_launch_vehicle(LaunchVehicle::DeltaIVHeavy);
    launch_history.set_launch_site(LaunchSite::Vandenberg);
    satellite.set_launch_history(launch_history);

    // Add payloads
    let optical_payload = Payload::optical_sensor("Advanced Optical Imager", 0.15);
    let radar_payload = Payload::radar_sensor("SAR Imager", 0.30);
    satellite.add_payload(optical_payload);
    satellite.add_payload(radar_payload);

    // Display information about the satellite
    println!("{}", satellite.display());
}
```

## Next Steps

The following features are planned for future development:

- [ ] Database abstraction layer
- [ ] Advanced orbital mechanics
- [ ] Catalog functionality
- [ ] CLI tools
- [ ] Visualization and simulation capabilities
- [ ] Coverage analysis
- [ ] Mission planning

## Command-Line Interface

A basic CLI tool is included:

```bash
# Run the CLI tool
cargo run --bin fmus-sat
```

## Project Structure

```
fmus-satellites/
├── src/
│   ├── bin/
│   │   ├── example.rs    # Example application
│   │   └── main.rs       # CLI tool entry point
│   ├── core/
│   │   ├── models/       # Core data models
│   │   ├── config.rs     # Configuration management
│   │   └── error.rs      # Error handling
│   └── lib.rs            # Library entry point
└── Cargo.toml            # Project configuration
```

## Building the Project

```bash
# Build the library and tools
cargo build

# Run the example application
cargo run --bin example

# Run the CLI tool
cargo run --bin fmus-sat
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.