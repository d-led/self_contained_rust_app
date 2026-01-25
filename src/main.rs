use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

use actix::prelude::*;
use actix_web::{web, App, Error, HttpRequest, HttpResponse, HttpServer, Responder};
use futures_util::StreamExt as _;
use log::info;
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

#[derive(RustEmbed)]
#[folder = "frontend/dist/"]
struct EmbeddedAssets;

#[derive(Message)]
#[rtype(result = "usize")]
struct Subscribe {
    tx: mpsc::UnboundedSender<CounterUpdate>,
}

#[derive(Message)]
#[rtype(result = "()")]
struct Unsubscribe {
    id: usize,
}

#[derive(Message)]
#[rtype(result = "i64")]
struct ApplyDelta {
    delta: i64,
}

#[derive(Message)]
#[rtype(result = "i64")]
struct GetCount;

#[derive(Message, Clone, Copy)]
#[rtype(result = "()")]
struct CounterUpdate {
    count: i64,
}

struct CounterActor {
    next_id: usize,
    count: i64,
    subscribers: HashMap<usize, mpsc::UnboundedSender<CounterUpdate>>,
}

impl CounterActor {
    fn new() -> Self {
        Self {
            next_id: 1,
            count: 0,
            subscribers: HashMap::new(),
        }
    }

    fn broadcast(&mut self) {
        let msg = CounterUpdate { count: self.count };
        self.subscribers.retain(|_, tx| tx.send(msg).is_ok());
    }
}

impl Actor for CounterActor {
    type Context = Context<Self>;
}

impl Handler<Subscribe> for CounterActor {
    type Result = usize;

    fn handle(&mut self, msg: Subscribe, _ctx: &mut Self::Context) -> Self::Result {
        let id = self.next_id;
        self.next_id += 1;
        self.subscribers.insert(id, msg.tx);
        id
    }
}

impl Handler<Unsubscribe> for CounterActor {
    type Result = ();

    fn handle(&mut self, msg: Unsubscribe, _ctx: &mut Self::Context) -> Self::Result {
        self.subscribers.remove(&msg.id);
    }
}

impl Handler<ApplyDelta> for CounterActor {
    type Result = i64;

    fn handle(&mut self, msg: ApplyDelta, _ctx: &mut Self::Context) -> Self::Result {
        self.count = self.count.saturating_add(msg.delta);
        self.broadcast();
        self.count
    }
}

impl Handler<GetCount> for CounterActor {
    type Result = i64;

    fn handle(&mut self, _msg: GetCount, _ctx: &mut Self::Context) -> Self::Result {
        self.count
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WsClientCommand {
    Get,
    Inc,
    Dec,
}

#[derive(Debug, Serialize)]
struct CounterPayload {
    count: i64,
}

async fn ws_route(
    req: HttpRequest,
    stream: web::Payload,
    counter: web::Data<Addr<CounterActor>>,
) -> Result<HttpResponse, Error> {
    let (res, mut session, mut msg_stream) = actix_ws::handle(&req, stream)?;

    let counter = counter.get_ref().clone();
    actix_web::rt::spawn(async move {
        let (tx, mut rx) = mpsc::unbounded_channel::<CounterUpdate>();
        let id = match counter.send(Subscribe { tx }).await {
            Ok(id) => id,
            Err(_) => return,
        };

        if let Ok(count) = counter.send(GetCount).await {
            let payload = CounterPayload { count };
            if let Ok(text) = serde_json::to_string(&payload) {
                if session.text(text).await.is_err() {
                    counter.do_send(Unsubscribe { id });
                    return;
                }
            }
        }

        loop {
            tokio::select! {
                Some(update) = rx.recv() => {
                    let payload = CounterPayload { count: update.count };
                    let Ok(text) = serde_json::to_string(&payload) else { continue; };
                    if session.text(text).await.is_err() {
                        break;
                    }
                }
                msg = msg_stream.next() => {
                    let Some(Ok(msg)) = msg else { break; };
                    match msg {
                        actix_ws::Message::Text(text) => {
                            let Ok(cmd) = serde_json::from_str::<WsClientCommand>(&text) else { continue; };
                            match cmd {
                                WsClientCommand::Get => {
                                    if let Ok(count) = counter.send(GetCount).await {
                                        let payload = CounterPayload { count };
                                        let Ok(text) = serde_json::to_string(&payload) else { continue; };
                                        if session.text(text).await.is_err() {
                                            break;
                                        }
                                    }
                                }
                                WsClientCommand::Inc => {
                                    let _ = counter.send(ApplyDelta { delta: 1 }).await;
                                }
                                WsClientCommand::Dec => {
                                    let _ = counter.send(ApplyDelta { delta: -1 }).await;
                                }
                            }
                        }
                        actix_ws::Message::Ping(bytes) => {
                            if session.pong(&bytes).await.is_err() {
                                break;
                            }
                        }
                        actix_ws::Message::Close(reason) => {
                            let _ = session.close(reason).await;
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        counter.do_send(Unsubscribe { id });
    });

    Ok(res)
}

#[derive(Serialize, Deserialize)]
struct CountResponse {
    count: i64,
}

async fn get_count(counter: web::Data<Addr<CounterActor>>) -> impl Responder {
    match counter.send(GetCount).await {
        Ok(count) => HttpResponse::Ok().json(CountResponse { count }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn inc(counter: web::Data<Addr<CounterActor>>) -> impl Responder {
    match counter.send(ApplyDelta { delta: 1 }).await {
        Ok(count) => HttpResponse::Ok().json(CountResponse { count }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn dec(counter: web::Data<Addr<CounterActor>>) -> impl Responder {
    match counter.send(ApplyDelta { delta: -1 }).await {
        Ok(count) => HttpResponse::Ok().json(CountResponse { count }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

fn guess_mime(path: &str) -> &'static str {
    mime_guess::from_path(path)
        .first_raw()
        .unwrap_or("application/octet-stream")
}

#[derive(Clone)]
enum StaticSource {
    Embedded,
    Filesystem { dir: PathBuf },
}

#[derive(Clone)]
struct StaticAssets {
    source: StaticSource,
}

impl StaticAssets {
    fn from_env() -> Self {
        let mode = std::env::var("STATIC_MODE").unwrap_or_else(|_| "embedded".to_string());
        if mode == "fs" {
            let dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "frontend/dist".to_string());
            return Self {
                source: StaticSource::Filesystem { dir: PathBuf::from(dir) },
            };
        }

        Self {
            source: StaticSource::Embedded,
        }
    }

    async fn get(&self, rel_path: &str) -> Option<Vec<u8>> {
        match &self.source {
            StaticSource::Embedded => EmbeddedAssets::get(rel_path).map(|a| a.data.into_owned()),
            StaticSource::Filesystem { dir } => {
                let full_path = safe_join(dir, rel_path)?;
                tokio::fs::read(full_path).await.ok()
            }
        }
    }
}

fn safe_join(base: &Path, rel: &str) -> Option<PathBuf> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return None;
    }

    if rel_path.components().any(|c| {
        matches!(
            c,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return None;
    }

    Some(base.join(rel_path))
}

async fn static_route(req: HttpRequest, assets: web::Data<StaticAssets>) -> HttpResponse {
    let requested = req.match_info().query("tail");
    let path = if requested.is_empty() {
        "index.html"
    } else {
        requested
    };

    let try_paths = if path.contains('.') {
        vec![path.to_string()]
    } else {
        vec!["index.html".to_string()]
    };

    for p in try_paths {
        if let Some(body) = assets.get(&p).await {
            return HttpResponse::Ok()
                .content_type(guess_mime(&p))
                .body(body);
        }
    }

    HttpResponse::NotFound().finish()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let counter = CounterActor::new().start();
    let assets = StaticAssets::from_env();

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    info!("listening on http://{}:{}", host, port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(counter.clone()))
            .app_data(web::Data::new(assets.clone()))
            .route("/ws", web::get().to(ws_route))
            .route("/api/count", web::get().to(get_count))
            .route("/api/inc", web::post().to(inc))
            .route("/api/dec", web::post().to(dec))
            .route("/{tail:.*}", web::get().to(static_route))
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{http::StatusCode, test};

    #[actix_rt::test]
    async fn counter_starts_at_zero_and_updates_via_http() {
        let counter = CounterActor::new().start();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(counter))
                .route("/api/count", web::get().to(get_count))
                .route("/api/inc", web::post().to(inc))
                .route("/api/dec", web::post().to(dec)),
        )
        .await;

        let resp = test::call_service(&app, test::TestRequest::get().uri("/api/count").to_request())
            .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: CountResponse = test::read_body_json(resp).await;
        assert_eq!(body.count, 0);

        let resp =
            test::call_service(&app, test::TestRequest::post().uri("/api/inc").to_request()).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: CountResponse = test::read_body_json(resp).await;
        assert_eq!(body.count, 1);

        let resp =
            test::call_service(&app, test::TestRequest::post().uri("/api/dec").to_request()).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: CountResponse = test::read_body_json(resp).await;
        assert_eq!(body.count, 0);
    }

    #[actix_rt::test]
    async fn counter_is_server_owned_and_accumulates_across_calls() {
        let counter = CounterActor::new().start();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(counter))
                .route("/api/inc", web::post().to(inc))
                .route("/api/count", web::get().to(get_count)),
        )
        .await;

        let resp =
            test::call_service(&app, test::TestRequest::post().uri("/api/inc").to_request()).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let resp =
            test::call_service(&app, test::TestRequest::post().uri("/api/inc").to_request()).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let resp = test::call_service(&app, test::TestRequest::get().uri("/api/count").to_request())
            .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: CountResponse = test::read_body_json(resp).await;
        assert_eq!(body.count, 2);
    }
}
