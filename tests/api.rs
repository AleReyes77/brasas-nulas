//! Pruebas de extremo a extremo sobre la aplicación real y una base en memoria.

use std::{
    net::IpAddr,
    path::PathBuf,
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use axum::{
    Json, Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
    routing::post,
};
use brasas_nulas::{
    config::{AppEnv, Config, Contact, StripeKeys},
    domain::calendar,
    http,
    services::{
        cache::Cache,
        house::House,
        live::Live,
        passwords,
        payments::{Gateway, sign},
    },
    store::Store,
};
use http_body_util::BodyExt;
use jiff::{ToSpan, civil::Date};
use serde_json::{Value, json};
use tower::ServiceExt;

const BASE: &str = "http://localhost:5570";
const TEAM: &str = "equipo@brasa.test";
const PASSWORD: &str = "clave-solo-para-pruebas";
const SECRET: &str = "whsec_prueba";

/// Carpeta con una interfaz mínima: las pruebas no dependen de `npm run build`.
static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sitio");
    std::fs::create_dir_all(root.join("dist")).expect("carpeta de prueba");
    std::fs::create_dir_all(root.join("static")).expect("carpeta de prueba");
    std::fs::write(root.join("dist/manifest.json"), r#"{"app.js":"app-1.js","app.css":"app-1.css"}"#)
        .expect("manifiesto");
    std::fs::write(root.join("dist/app-1.js"), "0").expect("archivo");
    root
});

fn config(stripe: Option<StripeKeys>) -> Config {
    Config {
        env: AppEnv::Development,
        host: IpAddr::from([127, 0, 0, 1]),
        port: 0,
        base_url: BASE.into(),
        database_url: String::new(),
        redis_url: None,
        admin_email: TEAM.into(),
        admin_password: PASSWORD.into(),
        admin_password_is_temporary: false,
        // Cada solicitud puede fingir otra dirección y no topar con el límite.
        trust_proxy: true,
        stripe,
        smtp_url: Some("smtp://nadie".into()),
        mail_from: "casa@brasa.test".into(),
        contact: Contact { email: "hola@brasa.test".into(), ..Contact::default() },
        uploads: ROOT.join("subidas"),
        root: ROOT.clone(),
    }
}

struct Site {
    app: Router,
    house: House,
}

async fn site_with(stripe: Option<StripeKeys>) -> Site {
    let config = Arc::new(config(stripe));
    let store = Store::open("sqlite::memory:").await.expect("base en memoria");
    store.set_admin(TEAM, &passwords::hash(PASSWORD.into()).await.expect("clave")).await.expect("equipo");
    let gateway = config.stripe.clone().map(Gateway::new).transpose().expect("pasarela");
    let house = House { config, store, cache: Cache::local(), live: Live::local(), gateway };
    Site { app: http::app(house.clone()).expect("aplicación"), house }
}

async fn site() -> Site {
    site_with(None).await
}

/// Cada solicitud llega desde otra dirección.
fn address() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("10.{}.{}.{}", number >> 16 & 255, number >> 8 & 255, number & 255)
}

async fn text(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.expect("cuerpo").to_bytes();
    String::from_utf8(bytes.to_vec()).expect("texto")
}

async fn body(response: Response<Body>) -> Value {
    serde_json::from_str(&text(response).await).expect("JSON")
}

fn cookie(response: &Response<Body>) -> String {
    let value = response.headers().get(header::SET_COOKIE).expect("cookie").to_str().expect("texto");
    value.split(';').next().unwrap_or_default().to_owned()
}

impl Site {
    async fn send(&self, request: Request<Body>) -> Response<Body> {
        self.app.clone().oneshot(request).await.expect("respuesta")
    }

    async fn get(&self, path: &str) -> Response<Body> {
        self.get_as("", path).await
    }

    async fn get_as(&self, cookie: &str, path: &str) -> Response<Body> {
        let request = Request::get(path).header("x-forwarded-for", address()).header(header::COOKIE, cookie);
        self.send(request.body(Body::empty()).expect("solicitud")).await
    }

    async fn post(&self, path: &str, body: &Value) -> Response<Body> {
        self.post_as("", path, body).await
    }

    async fn post_as(&self, cookie: &str, path: &str, body: &Value) -> Response<Body> {
        let request = Request::post(path)
            .header("x-forwarded-for", address())
            .header("sec-fetch-site", "same-origin")
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json");
        self.send(request.body(Body::from(body.to_string())).expect("solicitud")).await
    }

    async fn form(&self, cookie: &str, path: &str, body: &str) -> Response<Body> {
        let request = Request::post(path)
            .header("x-forwarded-for", address())
            .header("sec-fetch-site", "same-origin")
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        self.send(request.body(Body::from(body.to_owned())).expect("solicitud")).await
    }

    async fn sign_in(&self, email: &str, password: &str) -> String {
        let response = self.post("/api/cuenta/entrar", &json!({ "email": email, "password": password })).await;
        assert_eq!(response.status(), StatusCode::OK);
        cookie(&response)
    }

    /// El primer martes que se puede reservar: ese día no hay casos especiales.
    fn tuesday() -> Date {
        let tomorrow = House::today().tomorrow().expect("fecha");
        tomorrow.series(1.day()).find(|date| calendar::weekday(*date) == 2).expect("un martes")
    }

    fn request(zone: &str, party: i64) -> Value {
        json!({
            "date": Self::tuesday(), "time": "19:00", "party": party, "zone": zone, "experience": "a-la-carta",
            "name": "Ana Prueba", "email": "ana@correo.test", "phone": "+505 8888 0000", "accept": true,
        })
    }
}

#[tokio::test]
async fn public_pages_render_with_their_descriptions() {
    let site = site().await;
    for path in ["/", "/carta", "/hamburguesas/la-nueve", "/privacidad", "/cuenta"] {
        let response = site.get(path).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert!(response.headers().contains_key(header::CONTENT_SECURITY_POLICY), "{path}");
        let html = text(response).await;
        assert!(html.contains("<h1"), "{path}");
        assert!(!html.contains("style="), "{path}: la política no permite estilos en línea");
        if let Some((_, rest)) = html.split_once("application/ld+json\">") {
            let data = rest.split("</script>").next().unwrap_or_default();
            assert!(serde_json::from_str::<Value>(data).is_ok(), "{path}: datos estructurados");
        }
    }
    let home = text(site.get("/").await).await;
    assert!(home.contains("FAQPage") && home.contains("La Nueve"));
    assert!(!home.contains("aggregateRating"), "las opiniones de muestra no cuentan como nota");
    let map = text(site.get("/sitemap.xml").await).await;
    assert!(map.contains("/hamburguesas/doble-costra"));
}

#[tokio::test]
async fn unknown_addresses_answer_in_their_own_format() {
    let site = site().await;
    let page = site.get("/no-existe").await;
    assert_eq!(page.status(), StatusCode::NOT_FOUND);
    assert!(text(page).await.contains("Volver al inicio"));
    let api = site.get("/api/no-existe").await;
    assert_eq!(api.status(), StatusCode::NOT_FOUND);
    assert!(body(api).await["error"]["message"].is_string());
    assert_eq!(site.get("/hamburguesas/ninguna").await.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_table_is_booked_seen_and_cancelled() {
    let site = site().await;
    let mut request = Site::request("salon", 2);
    request["items"] = json!([{ "burger": "la-nueve", "quantity": 2 }]);
    let date = Site::tuesday();
    let before = body(site.get(&format!("/api/carta?date={date}")).await).await;
    let response = site.post("/api/reservas", &request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let booked = body(response).await;
    let url = booked["url"].as_str().expect("dirección").to_owned();
    assert_eq!(booked["code"].as_str().map(str::len), Some(9));

    let page = site.get(&url).await;
    assert_eq!(page.headers()[header::CACHE_CONTROL], "no-store");
    let html = text(page).await;
    assert!(html.contains("Ana Prueba") && html.contains("2 × La Nueve"));
    let file = text(site.get(&format!("{url}/calendario.ics")).await).await;
    assert!(file.starts_with("BEGIN:VCALENDAR\r\n"));
    let after = body(site.get(&format!("/api/carta?date={date}")).await).await;
    assert_eq!(before[0]["left"].as_i64().map(|left| left - 2), after[0]["left"].as_i64());
    assert_eq!(site.house.store.due_letters().await.expect("correo").len(), 1);

    assert_eq!(site.form("", &format!("{url}/cancelar"), "").await.status(), StatusCode::SEE_OTHER);
    assert!(text(site.get(&url).await).await.contains("Mesa cancelada"));
    let freed = body(site.get(&format!("/api/carta?date={date}")).await).await;
    assert_eq!(before, freed);
}

#[tokio::test]
async fn mistakes_come_back_next_to_each_field() {
    let site = site().await;
    let mut request = Site::request("salon", 2);
    request["email"] = json!("ana");
    request["phone"] = json!("12");
    request["accept"] = json!(false);
    let response = site.post("/api/reservas", &request).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let problem = body(response).await;
    let fields: Vec<_> = problem["error"]["fields"]
        .as_array()
        .expect("campos")
        .iter()
        .map(|field| field["field"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(fields, ["email", "phone", "accept"]);
    let mut trap = Site::request("salon", 2);
    trap["website"] = json!("http://basura.test");
    assert_eq!(body(site.post("/api/reservas", &trap).await).await["code"], "");
}

#[tokio::test]
async fn the_last_seats_are_not_sold_twice() {
    let site = site().await;
    // La barra tiene diez puestos y cada solicitud pide cuatro.
    let request = Site::request("barra", 4);
    let attempts = futures_util::future::join_all((0..6).map(|_| site.post("/api/reservas", &request))).await;
    let count = |status| attempts.iter().filter(|response| response.status() == status).count();
    assert_eq!((count(StatusCode::CREATED), count(StatusCode::CONFLICT)), (2, 4));
    let date = Site::tuesday();
    let hours = body(site.get(&format!("/api/horas?date={date}&party=4&experience=a-la-carta")).await).await;
    let slot =
        hours.as_array().and_then(|slots| slots.iter().find(|slot| slot["time"] == "19:00")).expect("la hora").clone();
    assert!(slot["zones"].as_array().expect("zonas").iter().all(|zone| zone["slug"] != "barra"));
}

#[tokio::test]
async fn prices_follow_the_season_and_the_coupon() {
    let site = site().await;
    let quote = |coupon: &'static str| {
        let body = json!({ "date": Site::tuesday(), "party": 2, "experience": "barra-de-la-brasa", "coupon": coupon });
        let site = &site;
        async move { site.post("/api/cotizar", &body).await }
    };
    let plain = body(quote("").await).await;
    let subtotal = plain["subtotal_cents"].as_i64().expect("importe");
    assert!([2 * 41_80, 2 * 34_20].contains(&subtotal), "{subtotal}");
    let cheaper = body(quote("capa9").await).await;
    assert_eq!(cheaper["discount_cents"].as_i64(), Some((subtotal * 9 + 50) / 100));
    let wrong = quote("NADA").await;
    assert_eq!(wrong.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body(wrong).await["error"]["fields"][0]["field"], "coupon");
}

#[tokio::test]
async fn people_have_their_own_account() {
    let site = site().await;
    let new = json!({ "name": "Luis Prueba", "email": "luis@correo.test", "phone": "", "password": "una clave larga", "accept": true });
    let created = site.post("/api/cuenta/registro", &new).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let session = cookie(&created);
    assert_eq!(site.post("/api/cuenta/registro", &new).await.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body(site.get_as(&session, "/api/cuenta").await).await["name"], "Luis Prueba");
    assert_eq!(body(site.get("/api/cuenta").await).await, Value::Null);

    site.post_as(&session, "/api/reservas", &Site::request("terraza", 2)).await;
    assert!(text(site.get_as(&session, "/cuenta").await).await.contains("Mesa a la carta"));

    let wrong = json!({ "email": "luis@correo.test", "password": "otra cosa" });
    assert_eq!(site.post("/api/cuenta/entrar", &wrong).await.status(), StatusCode::UNAUTHORIZED);
    let other = site.sign_in("LUIS@correo.test", "una clave larga").await;
    let change = json!({ "current": "una clave larga", "next": "otra clave larga" });
    assert_eq!(site.post_as(&session, "/api/cuenta/clave", &change).await.status(), StatusCode::OK);
    assert_eq!(body(site.get_as(&other, "/api/cuenta").await).await, Value::Null, "las otras sesiones se cierran");

    assert_eq!(site.get_as(&session, "/admin").await.status(), StatusCode::SEE_OTHER, "un cliente no entra al panel");
    let farewell = json!({ "password": "otra clave larga" });
    assert_eq!(site.post_as(&session, "/api/cuenta/borrar", &farewell).await.status(), StatusCode::OK);
    assert_eq!(body(site.get_as(&session, "/api/cuenta").await).await, Value::Null);
}

#[tokio::test]
async fn guessing_passwords_gets_slower() {
    let site = site().await;
    let guess = json!({ "email": TEAM, "password": "no-es" });
    let mut last = StatusCode::OK;
    for _ in 0..9 {
        last = site.post("/api/cuenta/entrar", &guess).await.status();
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS, "aunque cada intento llegue de otra dirección");
}

#[tokio::test]
async fn writes_from_other_sites_are_refused() {
    let site = site().await;
    let request = Request::post("/api/reservas")
        .header("sec-fetch-site", "cross-site")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(Site::request("salon", 2).to_string()))
        .expect("solicitud");
    assert_eq!(site.send(request).await.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_team_runs_the_house_from_the_panel() {
    let site = site().await;
    assert_eq!(site.get("/admin").await.status(), StatusCode::SEE_OTHER);
    let team = site.sign_in(TEAM, PASSWORD).await;
    let booked = body(site.post("/api/reservas", &Site::request("salon", 3)).await).await;
    let code = booked["code"].as_str().expect("código");
    let day = format!("/admin?fecha={}", Site::tuesday());
    assert!(text(site.get_as(&team, &day).await).await.contains(code));
    assert_eq!(
        site.form(&team, &format!("/admin/reservas/{code}/estado"), "status=sentada").await.status(),
        StatusCode::SEE_OTHER
    );
    assert!(text(site.get_as(&team, &day).await).await.contains("En la mesa"));
    assert!(text(site.get_as(&team, "/admin/buscar?q=ana%40correo").await).await.contains("Ana Prueba"));

    for table in ["burgers", "dishes", "experiences", "zones", "seasons", "coupons", "closures", "reviews"] {
        assert_eq!(site.get_as(&team, &format!("/admin/tablas/{table}")).await.status(), StatusCode::OK, "{table}");
    }
    for path in ["/admin/tablas/burgers/1", "/admin/tablas/seasons/nueva", "/admin/galeria"] {
        assert_eq!(site.get_as(&team, path).await.status(), StatusCode::OK, "{path}");
    }
    assert_eq!(site.get_as(&team, "/admin/tablas/users").await.status(), StatusCode::NOT_FOUND);

    let zone = "name=Sal%C3%B3n&slug=salon&description=Nuevo&seats=2&position=1&visible=1";
    assert_eq!(site.form(&team, "/admin/tablas/zones/1", zone).await.status(), StatusCode::SEE_OTHER);
    assert_eq!(site.post("/api/reservas", &Site::request("salon", 3)).await.status(), StatusCode::CONFLICT);
    let wrong = site.form(&team, "/admin/tablas/zones/1", &zone.replace("seats=2", "seats=muchos")).await;
    assert!(text(wrong).await.contains("Revisa este dato"));

    let closure = format!("date={}&reason=Feriado", Site::tuesday());
    assert_eq!(site.form(&team, "/admin/tablas/closures/nueva", &closure).await.status(), StatusCode::SEE_OTHER);
    let days = body(site.get("/api/calendario?experience=a-la-carta&party=2").await).await;
    let tuesday = Site::tuesday().to_string();
    let state = days
        .as_array()
        .and_then(|days| days.iter().find(|day| day["date"] == tuesday.as_str()))
        .expect("el martes")
        .clone();
    assert_eq!(state["state"], "cerrado");
}

fn upload(cookie: &str, bytes: &[u8]) -> Request<Body> {
    let mut form = b"--x\r\nContent-Disposition: form-data; name=\"alt\"\r\n\r\nUna foto\r\n\
        --x\r\nContent-Disposition: form-data; name=\"file\"; filename=\"foto.webp\"\r\n\r\n"
        .to_vec();
    form.extend_from_slice(bytes);
    form.extend_from_slice(b"\r\n--x--\r\n");
    Request::post("/admin/galeria")
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "multipart/form-data; boundary=x")
        .body(Body::from(form))
        .expect("solicitud")
}

#[tokio::test]
async fn only_real_pictures_reach_the_gallery() {
    let site = site().await;
    let team = site.sign_in(TEAM, PASSWORD).await;
    let page = site.send(upload(&team, b"<script>alert(1)</script>")).await;
    assert_eq!(page.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(site.send(upload(&team, b"RIFF\x10\0\0\0WEBPVP8 datos")).await.status(), StatusCode::SEE_OTHER);
    let media = site.house.store.gallery(true).await.expect("galería");
    let new = media.iter().find(|item| item.uploaded).expect("la nueva");
    let path = ROOT.join("subidas").join(&new.file);
    assert!(path.exists());
    assert_eq!(site.get(&format!("/subidas/{}", new.file)).await.status(), StatusCode::OK);
    site.form(&team, &format!("/admin/galeria/{}/borrar", new.id), "").await;
    assert!(!path.exists());
}

/// Una pasarela de mentira que anota lo que le piden.
async fn fake_stripe() -> (StripeKeys, Arc<Mutex<Vec<String>>>) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = |calls: &Arc<Mutex<Vec<String>>>, what: String| calls.lock().expect("registro").push(what);
    let (on_checkout, on_refund) = (Arc::clone(&calls), Arc::clone(&calls));
    let app = Router::new()
        .route(
            "/v1/checkout/sessions",
            post(move |body: String| {
                log(&on_checkout, body);
                async { Json(json!({ "id": "cs_1", "url": "https://checkout.stripe.com/c/prueba" })) }
            }),
        )
        .route(
            "/v1/refunds",
            post(move |body: String| {
                log(&on_refund, body);
                async { Json(json!({ "id": "re_1" })) }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("puerto");
    let api_base = format!("http://{}", listener.local_addr().expect("dirección"));
    tokio::spawn(async move { axum::serve(listener, app).await });
    (StripeKeys { secret: "sk_test".into(), webhook_secret: SECRET.into(), api_base }, calls)
}

#[tokio::test]
async fn online_payments_confirm_and_refund() {
    let (keys, calls) = fake_stripe().await;
    let site = site_with(Some(keys)).await;
    let mut request = Site::request("barra", 2);
    request["experience"] = json!("barra-de-la-brasa");
    request["payment"] = json!("en_linea");
    let booked = body(site.post("/api/reservas", &request).await).await;
    assert_eq!(booked["checkout"], "https://checkout.stripe.com/c/prueba");
    let url = booked["url"].as_str().expect("dirección").to_owned();
    assert!(text(site.get(&url).await).await.contains("Falta completar el pago"));

    let notice = json!({
        "id": "evt_1", "type": "checkout.session.completed",
        "data": { "object": { "client_reference_id": booked["code"], "payment_status": "paid", "payment_intent": "pi_1" } },
    })
    .to_string();
    let deliver = |signature: String| {
        let request = Request::post("/api/pagos/aviso").header("stripe-signature", signature);
        site.send(request.body(Body::from(notice.clone())).expect("solicitud"))
    };
    let now = jiff::Timestamp::now().as_second();
    assert_eq!(deliver(format!("t={now},v1=00")).await.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let signature = format!("t={now},v1={}", sign(SECRET, &notice, now));
    // Stripe puede avisar dos veces lo mismo.
    assert_eq!(deliver(signature.clone()).await.status(), StatusCode::NO_CONTENT);
    assert_eq!(deliver(signature).await.status(), StatusCode::NO_CONTENT);
    assert!(text(site.get(&url).await).await.contains("Tu mesa está lista"));
    assert_eq!(site.house.store.due_letters().await.expect("correo").len(), 1);

    let team = site.sign_in(TEAM, PASSWORD).await;
    let code = booked["code"].as_str().expect("código");
    site.form(&team, &format!("/admin/reservas/{code}/estado"), "status=cancelada").await;
    assert!(text(site.get(&url).await).await.contains("Devolvimos el pago completo"));
    let calls = calls.lock().expect("registro");
    assert_eq!(calls.len(), 2);
    assert!(calls[1].contains("payment_intent=pi_1"));
}

#[tokio::test]
async fn only_guests_who_came_can_write_a_review() {
    let site = site().await;
    let booked = body(site.post("/api/reservas", &Site::request("salon", 2)).await).await;
    let (code, url) = (booked["code"].as_str().expect("código"), booked["url"].as_str().expect("dirección"));
    let opinion = "rating=5&body=La+brasa+se+siente+en+cada+bocado.";
    assert_eq!(site.form("", &format!("{url}/opinion"), opinion).await.status(), StatusCode::CONFLICT);
    site.house.store.set_status(code, "completada").await.expect("terminó");
    assert_eq!(site.form("", &format!("{url}/opinion"), opinion).await.status(), StatusCode::SEE_OTHER);
    assert_eq!(site.form("", &format!("{url}/opinion"), opinion).await.status(), StatusCode::CONFLICT);
    assert!(
        site.house.store.reviews().await.expect("opiniones").iter().all(|review| review.sample),
        "la casa la revisa antes"
    );
}

#[tokio::test]
async fn watchers_hear_about_changes() {
    let site = site().await;
    let mut listener = site.house.live.listen();
    site.post("/api/reservas", &Site::request("salon", 2)).await;
    let news = tokio::time::timeout(std::time::Duration::from_secs(5), listener.recv())
        .await
        .expect("a tiempo")
        .expect("aviso");
    assert_eq!(news, Site::tuesday().to_string());
}
