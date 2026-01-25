use actix::Actor;
use actix_web::HttpServer;
use actix_web::{web, App};
use log::info;

use self_contained_rust_app::{
    app::configure_routes, counter::CounterActor, static_assets::StaticAssets,
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let counter = CounterActor::new().start();
    let assets = StaticAssets::from_env();
    info!("{}", assets.source_description());

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let clickable_host = match host.as_str() {
        "0.0.0.0" | "::" => "localhost",
        other => other,
    };
    info!("listening on http://{}:{}", clickable_host, port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(counter.clone()))
            .app_data(web::Data::new(assets.clone()))
            .configure(configure_routes)
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}
