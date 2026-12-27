//! Rutas, capas y estado compartido del servidor.

mod account;
mod admin;
mod api;
mod assets;
mod error;
mod ics;
mod limit;
mod pages;
mod security;
mod seo;
mod session;
mod uploads;
mod view;

use std::{path::Path, sync::Arc, time::Duration};

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Request, StatusCode, header},
    middleware,
    routing::{get, post},
};
use tower::ServiceBuilder;
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    services::ServeDir,
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{config::AppEnv, services::house::House};
use assets::Assets;
use limit::{LoginLimit, RateLimit};

const BODY_LIMIT: usize = 64 * 1024;
const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

#[derive(Clone)]
pub struct AppState {
    house: House,
    assets: Arc<Assets>,
    logins: LoginLimit,
}

/// Arma la aplicación completa. Las pruebas usan esta misma función.
pub fn app(house: House) -> anyhow::Result<Router> {
    let development = house.config.env == AppEnv::Development;
    let config = Arc::clone(&house.config);
    std::fs::create_dir_all(&config.uploads)?;
    let state = AppState {
        assets: Arc::new(Assets::load(&config.root.join("dist"), development)?),
        house,
        logins: LoginLimit::new(),
    };

    // Mirar horas ocurre en cada cambio del formulario; reservar, una vez.
    let read_limit = RateLimit::per_minute(300, 80, config.trust_proxy);
    let write_limit = RateLimit::per_minute(12, 8, config.trust_proxy);
    // El código abre la reserva: este límite impide probar códigos al azar.
    let private_limit = RateLimit::per_minute(60, 30, config.trust_proxy);
    let admin_limit = RateLimit::per_minute(180, 60, config.trust_proxy);

    let reads = Router::new()
        .route("/api/carta", get(api::burgers))
        .route("/api/calendario", get(api::calendar))
        .route("/api/horas", get(api::hours))
        .route("/api/cotizar", post(api::quote))
        .route("/api/cuenta", get(account::me))
        .route("/api/en-vivo", get(api::live))
        .route_layer(middleware::from_fn_with_state(read_limit, limit::enforce));
    let writes = Router::new()
        .route("/api/reservas", post(api::book))
        .route("/api/cuenta/registro", post(account::register))
        .route("/api/cuenta/entrar", post(account::sign_in))
        .route("/api/cuenta/salir", post(account::sign_out))
        .route("/api/cuenta/datos", post(account::update))
        .route("/api/cuenta/clave", post(account::change_password))
        .route("/api/cuenta/borrar", post(account::erase))
        .route_layer(middleware::from_fn_with_state(state.clone(), security::own_writes))
        .route_layer(middleware::from_fn_with_state(write_limit, limit::enforce));
    let private = Router::new()
        .route("/cuenta", get(pages::account))
        .route("/reserva/{code}", get(pages::reservation))
        .route("/reserva/{code}/calendario.ics", get(pages::calendar_file))
        .route("/reserva/{code}/cancelar", post(pages::cancel))
        .route("/reserva/{code}/opinion", post(pages::review))
        .route_layer(middleware::from_fn_with_state(state.clone(), security::own_writes))
        .route_layer(middleware::from_fn(security::private))
        .route_layer(middleware::from_fn_with_state(private_limit, limit::enforce));
    let admin = Router::new()
        .route("/admin", get(admin::day))
        .route("/admin/buscar", get(admin::search))
        .route("/admin/clientes/borrar", post(admin::erase_customer))
        .route("/admin/reservas/{code}/estado", post(admin::set_status))
        .route(
            "/admin/galeria",
            get(admin::gallery).post(admin::upload).layer(DefaultBodyLimit::max(uploads::MAX_BYTES + BODY_LIMIT)),
        )
        .route("/admin/galeria/{id}/ver", post(admin::show_media))
        .route("/admin/galeria/{id}/borrar", post(admin::delete_media))
        .route("/admin/tablas/{table}", get(admin::table))
        .route("/admin/tablas/{table}/{id}", get(admin::row).post(admin::save))
        .route("/admin/tablas/{table}/{id}/borrar", post(admin::delete))
        .route_layer(middleware::from_fn_with_state(state.clone(), security::own_writes))
        .route_layer(middleware::from_fn(security::private))
        .route_layer(middleware::from_fn_with_state(admin_limit, limit::enforce));
    let site = Router::new()
        .route("/", get(pages::home))
        .route("/carta", get(pages::menu))
        .route("/hamburguesas/{slug}", get(pages::burger))
        .route("/privacidad", get(pages::privacy))
        .route("/robots.txt", get(pages::robots))
        .route("/sitemap.xml", get(pages::sitemap))
        .route("/health/live", get(|| async { "ok" }))
        .route("/health/ready", get(pages::ready))
        // Llega desde los servidores de Stripe: se protege con su firma.
        .route("/api/pagos/aviso", post(api::payment_notice));

    let static_cache = if development { "no-cache" } else { "public, max-age=604800" };
    let router = Router::new()
        .merge(site)
        .merge(reads)
        .merge(writes)
        .merge(private)
        .merge(admin)
        .fallback(pages::not_found)
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(CompressionLayer::new())
        // `dist/` lleva la huella en el nombre: puede guardarse para siempre.
        .nest_service("/build", files(&config.root.join("dist"), "public, max-age=31536000, immutable"))
        .nest_service("/static", files(&config.root.join("static"), static_cache))
        .nest_service("/subidas", files(&config.uploads, "public, max-age=31536000, immutable"))
        .layer(
            ServiceBuilder::new()
                .layer(SetRequestIdLayer::new(REQUEST_ID, MakeRequestUuid))
                .layer(TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
                    let id = request.headers().get(&REQUEST_ID).and_then(|id| id.to_str().ok()).unwrap_or("-");
                    tracing::info_span!("http", method = %request.method(), path = public_path(request.uri().path()), id)
                }))
                .layer(PropagateRequestIdLayer::new(REQUEST_ID))
                .layer(middleware::from_fn_with_state(state.clone(), security::headers))
                .layer(CatchPanicLayer::new())
                .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(60))),
        )
        .with_state(state);
    Ok(router)
}

/// La ruta que va al registro. El código de una reserva da acceso a ella, así
/// que no se escribe; la consulta tampoco.
fn public_path(path: &str) -> &str {
    [("/reserva/", "/reserva/…"), ("/admin/reservas/", "/admin/reservas/…")]
        .into_iter()
        .find_map(|(prefix, public)| path.starts_with(prefix).then_some(public))
        .unwrap_or(path)
}

type Files = tower_http::set_header::SetResponseHeader<ServeDir, HeaderValue>;

fn files(folder: &Path, cache: &'static str) -> Files {
    use tower::Layer;
    let serve = ServeDir::new(folder).precompressed_br().precompressed_gzip().append_index_html_on_directories(false);
    SetResponseHeaderLayer::if_not_present(header::CACHE_CONTROL, HeaderValue::from_static(cache)).layer(serve)
}

#[cfg(test)]
mod tests {
    use super::public_path;

    #[test]
    fn booking_codes_stay_out_of_the_log() {
        assert_eq!(public_path("/reserva/ABCD23456/cancelar"), "/reserva/…");
        assert_eq!(public_path("/admin/reservas/ABCD23456/estado"), "/admin/reservas/…");
        assert_eq!(public_path("/carta"), "/carta");
    }
}
