use actix::Addr;
use actix_web::{web, Error, HttpRequest, HttpResponse};
use futures_util::StreamExt as _;
use log::info;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::counter::{ApplyDelta, CounterActor, CounterUpdate, GetCount, Subscribe, Unsubscribe};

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

pub async fn ws_route(
    req: HttpRequest,
    stream: web::Payload,
    counter: web::Data<Addr<CounterActor>>,
) -> Result<HttpResponse, Error> {
    let source = client_ip(&req).unwrap_or_else(|| "<unknown>".to_string());
    info!("websocket connection established from {}", source);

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

fn client_ip(req: &HttpRequest) -> Option<String> {
    // Prefer explicit forwarding headers (when behind a proxy),
    // otherwise fall back to the TCP peer address.
    if let Some(h) = req.headers().get("x-forwarded-for") {
        if let Ok(s) = h.to_str() {
            if let Some(first) = s
                .split(',')
                .next()
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
            {
                return Some(first.to_string());
            }
        }
    }

    if let Some(h) = req.headers().get("x-real-ip") {
        if let Ok(s) = h.to_str() {
            let s = s.trim();
            if !s.is_empty() {
                return Some(s.to_string());
            }
        }
    }

    req.peer_addr().map(|a| a.ip().to_string())
}
