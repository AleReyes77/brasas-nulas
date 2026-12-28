//! Datos estructurados y mapa del sitio para buscadores.

use std::fmt::Write as _;

use serde_json::{Value, json};

use super::view::{ADDRESS, LATITUDE, LONGITUDE, Shell};
use crate::{
    services::house::House,
    store::{Burger, Dish},
};

/// Preguntas que se muestran en la portada y también se describen a los buscadores.
pub const FAQ: &[(&str, &str)] = &[
    (
        "¿Dónde queda Brasas Nulas?",
        "En Managua, sobre la Carretera a Masaya. Hay parqueo propio y la terraza se ve desde la calle.",
    ),
    (
        "¿Hace falta reservar para comer una hamburguesa?",
        "No es obligatorio, pero de cada hamburguesa hacemos un número fijo al día. Si reservas, puedes dejar apartada la tuya.",
    ),
    (
        "¿Tienen hamburguesas sin carne?",
        "Sí. La Huerta lleva un disco de remolacha y frijol, bocados de garbanzo y mayonesa vegetal, y pasa por la misma brasa.",
    ),
    (
        "¿Se puede cancelar una reserva?",
        "Sí, desde el enlace de tu reserva. Hasta 24 horas antes es gratis y, si pagaste en línea, te devolvemos todo.",
    ),
    (
        "¿Por qué cambian los precios?",
        "Porque hay temporadas: de martes a jueves suele costar menos y en fiestas un poco más. El precio que ves al reservar es el que pagas.",
    ),
    (
        "¿Qué hago si tengo una alergia?",
        "Cada hamburguesa dice sus alérgenos. Escríbelo también en las notas de tu reserva y la cocina lo tendrá en cuenta.",
    ),
];

fn usd(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn restaurant(base: &str, shell: &Shell, rating: Option<(f64, i64)>) -> Value {
    let hours = |days: &[&str], closes: &str| json!({ "@type": "OpeningHoursSpecification", "dayOfWeek": days, "opens": "12:00", "closes": closes });
    let mut restaurant = json!({
        "@type": "Restaurant",
        "@id": format!("{base}/#restaurante"),
        "name": "Brasas Nulas",
        "url": format!("{base}/"),
        "description": shell.description,
        "slogan": "Hamburguesas a la brasa, capa por capa",
        "image": [format!("{base}/static/img/compartir.webp"), format!("{base}/static/img/la-nueve-1600.webp")],
        "servesCuisine": ["Hamburguesas", "Parrilla"],
        "priceRange": "US$15 a US$75",
        "currenciesAccepted": "USD, NIO",
        "acceptsReservations": format!("{base}/#reservas"),
        "hasMenu": format!("{base}/carta"),
        "address": { "@type": "PostalAddress", "streetAddress": "Carretera a Masaya", "addressLocality": "Managua", "addressCountry": "NI" },
        "geo": { "@type": "GeoCoordinates", "latitude": LATITUDE, "longitude": LONGITUDE },
        "openingHoursSpecification": [
            hours(&["Tuesday", "Wednesday", "Thursday"], "22:00"),
            hours(&["Friday", "Saturday"], "23:59"),
            hours(&["Sunday"], "21:00"),
        ],
        "sameAs": shell.socials().iter().map(|(_, url)| *url).collect::<Vec<_>>(),
    });
    if !shell.contact.phone.is_empty() {
        restaurant["telephone"] = json!(shell.contact.phone);
    }
    // Solo cuentan las opiniones de clientes: las de muestra no se declaran.
    if let Some((average, count)) = rating {
        restaurant["aggregateRating"] =
            json!({ "@type": "AggregateRating", "ratingValue": format!("{average:.1}"), "reviewCount": count });
    }
    restaurant
}

pub fn home(base: &str, shell: &Shell, rating: Option<(f64, i64)>) -> Value {
    let questions: Vec<_> = FAQ
        .iter()
        .map(|(question, answer)| json!({ "@type": "Question", "name": question, "acceptedAnswer": { "@type": "Answer", "text": answer } }))
        .collect();
    json!({
        "@context": "https://schema.org",
        "@graph": [
            restaurant(base, shell, rating),
            { "@type": "WebSite", "@id": format!("{base}/#sitio"), "name": "Brasas Nulas", "url": format!("{base}/"), "inLanguage": "es-NI" },
            { "@type": "FAQPage", "@id": format!("{base}/#preguntas"), "mainEntity": questions },
        ],
    })
}

fn burger_item(base: &str, burger: &Burger, price_cents: i64) -> Value {
    json!({
        "@type": "MenuItem",
        "name": burger.name,
        "description": burger.description,
        "url": format!("{base}/hamburguesas/{}", burger.slug),
        "image": format!("{base}/static/img/{}-1600.webp", burger.image),
        "offers": { "@type": "Offer", "price": usd(price_cents), "priceCurrency": "USD" },
    })
}

fn crumbs(base: &str, trail: &[(&str, &str)]) -> Value {
    let steps: Vec<_> = trail
        .iter()
        .enumerate()
        .map(|(index, (name, path))| json!({ "@type": "ListItem", "position": index + 1, "name": name, "item": format!("{base}{path}") }))
        .collect();
    json!({ "@type": "BreadcrumbList", "itemListElement": steps })
}

pub fn menu(base: &str, burgers: &[(&Burger, i64)], sections: &[(&str, &[Dish])]) -> Value {
    let mut parts = vec![json!({
        "@type": "MenuSection",
        "name": "Hamburguesas",
        "hasMenuItem": burgers.iter().map(|(burger, price)| burger_item(base, burger, *price)).collect::<Vec<_>>(),
    })];
    parts.extend(sections.iter().map(|(title, dishes)| {
        let items: Vec<_> = dishes
            .iter()
            .map(|dish| {
                json!({
                    "@type": "MenuItem", "name": dish.name, "description": dish.description,
                    "offers": { "@type": "Offer", "price": usd(dish.price_cents), "priceCurrency": "USD" },
                })
            })
            .collect();
        json!({ "@type": "MenuSection", "name": title, "hasMenuItem": items })
    }));
    json!({
        "@context": "https://schema.org",
        "@graph": [
            { "@type": "Menu", "name": "Carta de Brasas Nulas", "url": format!("{base}/carta"), "inLanguage": "es-NI", "hasMenuSection": parts },
            crumbs(base, &[("Inicio", "/"), ("Carta", "/carta")]),
        ],
    })
}

pub fn burger(base: &str, shell: &Shell, burger: &Burger, price_cents: i64) -> Value {
    let path = format!("/hamburguesas/{}", burger.slug);
    json!({
        "@context": "https://schema.org",
        "@graph": [
            burger_item(base, burger, price_cents),
            { "@type": "Restaurant", "@id": format!("{base}/#restaurante"), "name": "Brasas Nulas", "url": format!("{base}/"), "address": ADDRESS, "image": shell.image },
            crumbs(base, &[("Inicio", "/"), ("Carta", "/carta"), (&burger.name, &path)]),
        ],
    })
}

pub fn sitemap(base: &str, burgers: &[Burger]) -> String {
    let today = House::today();
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" \
         xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\">\n",
    );
    let mut add = |path: &str, image: &str| {
        // Los precios de temporada cambian estas páginas cada día.
        let _ = writeln!(
            xml,
            "  <url><loc>{base}{path}</loc><lastmod>{today}</lastmod><image:image><image:loc>{base}/static/img/{image}.webp</image:loc></image:image></url>"
        );
    };
    add("/", "compartir");
    add("/carta", "la-nueve-1600");
    for burger in burgers {
        add(&format!("/hamburguesas/{}", burger.slug), &format!("{}-1600", burger.image));
    }
    let _ = write!(xml, "  <url><loc>{base}/privacidad</loc></url>\n</urlset>\n");
    xml
}
