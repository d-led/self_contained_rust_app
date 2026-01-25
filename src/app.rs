use actix_web::web;

use crate::{
    http_api::{dec, get_count, inc},
    static_assets::static_route,
    ws::ws_route,
};

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/ws", web::get().to(ws_route))
        .route("/api/count", web::get().to(get_count))
        .route("/api/inc", web::post().to(inc))
        .route("/api/dec", web::post().to(dec))
        .route("/{tail:.*}", web::get().to(static_route));
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix::Actor;
    use actix_web::{http::StatusCode, test, App};

    use crate::http_api::CountResponse;
    use crate::static_assets::StaticAssets;

    #[actix_rt::test]
    async fn counter_starts_at_zero_and_updates_via_http() {
        let counter = crate::counter::CounterActor::new().start();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(counter))
                .app_data(web::Data::new(StaticAssets::embedded()))
                .configure(configure_routes),
        )
        .await;

        let resp = test::call_service(
            &app,
            test::TestRequest::get().uri("/api/count").to_request(),
        )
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
        let counter = crate::counter::CounterActor::new().start();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(counter))
                .app_data(web::Data::new(StaticAssets::embedded()))
                .configure(configure_routes),
        )
        .await;

        let resp =
            test::call_service(&app, test::TestRequest::post().uri("/api/inc").to_request()).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let resp =
            test::call_service(&app, test::TestRequest::post().uri("/api/inc").to_request()).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let resp = test::call_service(
            &app,
            test::TestRequest::get().uri("/api/count").to_request(),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: CountResponse = test::read_body_json(resp).await;
        assert_eq!(body.count, 2);
    }
}
