mod api;
mod db;
mod error;
mod handler;
mod service;
mod settings;

use std::path::PathBuf;

use axum::{Extension, extract::Request};
use clap::Parser;
use config::Config;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, timeout::TimeoutLayer, trace::TraceLayer};
use tracing::{debug_span, info};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, clap::Parser)]
#[command(version, about, long_about = None)]
struct CliArgs {
    #[arg(short, long)]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() {
    let args = CliArgs::parse();

    let mut config_builder = Config::builder().add_source(config::Environment::with_prefix("MXOB"));
    if let Some(config_file) = args.config {
        config_builder = config_builder.add_source(config::File::from(config_file));
    }
    let setting = config_builder
        .build()
        .unwrap()
        .try_deserialize::<settings::Settings>()
        .unwrap();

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

    let pool = sqlx::PgPool::connect(&setting.database.uri).await.unwrap();

    sqlx::migrate!().run(&pool).await.unwrap();

    let appservice = service::matrix::MatrixAppService::new(
        setting.matrix.homeserver_url.parse().unwrap(),
        setting.matrix.server_name.parse().unwrap(),
        setting.matrix.as_token,
        setting.matrix.device_id.into(),
        setting.matrix.sender_localpart,
        setting.matrix.user_prefix,
        setting.matrix.room_alias_prefix,
        setting.matrix.namespaces,
    )
    .unwrap();

    // ensure sender exists
    {
        let sender = appservice.sender().await.unwrap();
        info!(?sender, "try to register sender to ensure it exists");
        sender.register().await.unwrap();
    }

    let state = api::state::AppState::new(pool, setting.matrix.hs_token, appservice);

    serve(state, setting.application.addr, setting.application.timeout).await
}

pub async fn serve(state: api::state::AppState, addr: String, timeout: std::time::Duration) {
    let api_router = api::router();

    let app = api_router.layer(
        ServiceBuilder::new()
            .layer(Extension(state))
            .layer(TraceLayer::new_for_http().make_span_with(|req: &Request| {
                debug_span!(
                    "request",
                    method = %req.method(),
                    uri = %req.uri(),
                    path = req.uri().path(),
                    version = ?req.version(),
                    trace_id = %uuid::Uuid::new_v4(),
                    headers = ?req.headers(),
                    user_id = tracing::field::Empty,
                )
            }))
            .layer(TimeoutLayer::with_status_code(
                axum::http::StatusCode::REQUEST_TIMEOUT,
                timeout,
            ))
            .layer(CorsLayer::new()),
    );

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    info!("Listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap()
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
