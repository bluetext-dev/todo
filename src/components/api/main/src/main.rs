mod bluetext;
mod endpoints;

use std::error::Error;
use std::sync::Arc;

use ::bluetext::{ComponentConfig, EndpointSet};
use endpoints::{Api, app, cli};
use todo_part_gates::{Gates, GatesParts};
use todo_part_logic::{Logic, LogicParts};
use todo_part_state::State;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = bluetext::config::open()?;

    let state = Arc::new(State::assemble(&config).await?);
    let parts = LogicParts {
        state: state.clone(),
    };
    let logic = Arc::new(Logic::assemble(&config, parts).await?);
    let gates = Gates::assemble(&config, GatesParts { logic, state }).await?;

    let api = Arc::new(Api {
        gates,
        issuer: links::issuer::bluetext::connect(&config.link("issuer")?).await?,
        audience: bluetext::values::Values::read(&config)
            .auth_client()
            .to_string(),
    });
    tokio::try_join!(
        serve(&config, "app", app::endpoint_set(api.clone())),
        serve(&config, "cli", cli::endpoint_set(api)),
    )?;
    Ok(())
}

async fn serve(
    config: &ComponentConfig,
    interface: &str,
    endpoints: EndpointSet,
) -> Result<(), Box<dyn Error>> {
    let at = config.serving(interface)?.coordinate;
    let address = format!("{}:{}", at.host, at.port).parse()?;
    Ok(::bluetext::serve(endpoints, address, &at.base_path).await?)
}
