mod api;
mod db;
mod service;
mod settings;

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use config::Config;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, timeout::TimeoutLayer, trace::TraceLayer};
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, clap::Parser)]
#[command(version, about, long_about = None)]
struct CliArgs {
    #[arg(short, long)]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = CliArgs::parse();

    let mut config_builder = Config::builder().add_source(config::Environment::with_prefix("MXOB"));
    if let Some(config_file) = args.config {
        config_builder = config_builder.add_source(config::File::from(config_file));
    }
    let setting = config_builder
        .build()?
        .try_deserialize::<settings::Settings>()?;

    let file_appender =
        tracing_appender::rolling::daily(setting.application.log_dir, setting.application.log_file);
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let console = fmt::Layer::new().with_writer(std::io::stdout).pretty();
    let inspector = fmt::Layer::new().with_writer(non_blocking).with_ansi(false);

    tracing_subscriber::registry()
        .with(console)
        .with(inspector)
        .with(EnvFilter::from_default_env())
        .init();

    let pool = sqlx::PgPool::connect(&setting.database.uri).await?;

    sqlx::migrate!().run(&pool).await?;

    Ok(())
    // let matrix_client = service::matrix::MatrixClient::new(
    //     "".parse()?,
    //     Some(device_id!("").to_owned()),
    //     "admin".to_string(),
    //     Namespaces::new(),
    // )?;
    //
    // let state = api::state::AppState::new(pool, setting.matrix.hs_token, matrix_client);
    //
    // serve(state, setting.application.addr, setting.application.timeout).await
}

pub async fn serve(
    state: api::state::AppState,
    addr: String,
    timeout: std::time::Duration,
) -> anyhow::Result<()> {
    let api_router = api::router(state);

    let app = api_router.layer(
        ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(TimeoutLayer::with_status_code(
                axum::http::StatusCode::REQUEST_TIMEOUT,
                timeout,
            ))
            .layer(CorsLayer::new()),
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler")
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal;

        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {}
    }
}
