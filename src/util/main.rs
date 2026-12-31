extern crate libc;

use clap::Parser;
use tracing::{debug, error, info, trace};

use tracing_subscriber::FmtSubscriber;
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

use driver_pal::hal::{HalDelay, HalInst};
use radio::helpers::do_operation;
use radio_sx128x::prelude::*;

mod options;
use options::*;

/// Build the log filter: `--log-level` sets the default level and `driver_pal` is silenced,
/// then any `RUST_LOG` directives are applied on top so they take precedence
fn log_filter(level: LevelFilter) -> EnvFilter {
    let filter = EnvFilter::from_default_env()
        .add_directive(level.into())
        .add_directive("driver_pal=off".parse().unwrap())
        .add_directive("driver_cp2130=info".parse().unwrap());

    filter
}

fn main() {
    // Load options
    let opts = Options::parse();

    // Initialise logging
    let _ = FmtSubscriber::builder()
        .with_env_filter(log_filter(opts.log_level))
        .without_time()
        .try_init();

    debug!("Connecting to platform SPI");
    trace!("with config: {:?}", opts.spi_config);

    let HalInst { base: _, spi, pins } = match HalInst::load(&opts.spi_config) {
        Ok(v) => v,
        Err(e) => {
            error!("Error connecting to platform HAL: {:?}", e);
            return;
        }
    };

    let rf_config = opts.rf_config();

    debug!("Config: {:?}", rf_config);

    info!("Initialising Radio");
    let mut radio = Sx128x::spi(
        spi,
        pins.busy,
        pins.ready,
        pins.reset,
        HalDelay {},
        &rf_config,
    )
    .expect("error creating device");

    let operation = opts.command.operation();

    info!("Executing command");
    match &opts.command {
        Command::FirmwareVersion => {
            let version = radio
                .firmware_version()
                .expect("error fetching chip version");
            info!("Silicon version: 0x{:X}", version);
        }
        _ => {
            if let Some(syncword) = opts.syncword {
                if let Err(e) = radio.set_syncword(1, &syncword.0) {
                    error!("Error setting syncword: {:?}", e);
                }
                debug!("Syncword: 0x{:x?}", syncword.0);
            }
            do_operation(&mut radio, operation.unwrap()).expect("error executing command");
        }
    }

    //let _ = radio.set_state(State::Sleep);
}
