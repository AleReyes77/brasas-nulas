-- Los precios se guardan en centavos de dólar; las horas, en minutos desde la medianoche.

CREATE TABLE users (
    id            INTEGER PRIMARY KEY,
    email         TEXT NOT NULL UNIQUE COLLATE NOCASE,
    name          TEXT NOT NULL,
    phone         TEXT NOT NULL DEFAULT '',
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL DEFAULT 'cliente' CHECK (role IN ('cliente', 'admin')),
    created_at    INTEGER NOT NULL
) STRICT;

-- Solo se guarda la huella del identificador: quien lea la base no puede entrar.
CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
) STRICT;
CREATE INDEX sessions_user ON sessions (user_id);

CREATE TABLE burgers (
    id          INTEGER PRIMARY KEY,
    slug        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    tagline     TEXT NOT NULL,
    description TEXT NOT NULL,
    layers      TEXT NOT NULL,             -- una capa por línea, de arriba abajo
    allergens   TEXT NOT NULL DEFAULT '',
    price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
    daily_stock INTEGER NOT NULL CHECK (daily_stock >= 0),
    image       TEXT NOT NULL,
    visible     INTEGER NOT NULL DEFAULT 1,
    position    INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE dishes (
    id          INTEGER PRIMARY KEY,
    section     TEXT NOT NULL CHECK (section IN ('entradas', 'guarniciones', 'postres', 'bebidas')),
    name        TEXT NOT NULL,
    description TEXT NOT NULL,
    price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
    image       TEXT NOT NULL DEFAULT '',
    visible     INTEGER NOT NULL DEFAULT 1,
    position    INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE zones (
    id          INTEGER PRIMARY KEY,
    slug        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    description TEXT NOT NULL,
    seats       INTEGER NOT NULL CHECK (seats >= 0),
    visible     INTEGER NOT NULL DEFAULT 1,
    position    INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE experiences (
    id          INTEGER PRIMARY KEY,
    slug        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    summary     TEXT NOT NULL,
    description TEXT NOT NULL,
    minutes     INTEGER NOT NULL CHECK (minutes BETWEEN 30 AND 300),
    price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
    min_party   INTEGER NOT NULL CHECK (min_party >= 1),
    max_party   INTEGER NOT NULL CHECK (max_party >= min_party),
    weekdays    TEXT NOT NULL DEFAULT '1234567',   -- 1 lunes … 7 domingo
    from_min    INTEGER NOT NULL DEFAULT 0,
    to_min      INTEGER NOT NULL DEFAULT 1440,
    zone_id     INTEGER REFERENCES zones (id),     -- si solo existe en un lugar de la casa
    image       TEXT NOT NULL,
    visible     INTEGER NOT NULL DEFAULT 1,
    position    INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE seasons (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL,
    note      TEXT NOT NULL DEFAULT '',
    starts_on TEXT NOT NULL,
    ends_on   TEXT NOT NULL CHECK (ends_on >= starts_on),
    weekdays  TEXT NOT NULL DEFAULT '1234567',
    percent   INTEGER NOT NULL CHECK (percent BETWEEN -90 AND 200),
    visible   INTEGER NOT NULL DEFAULT 1
) STRICT;

CREATE TABLE coupons (
    id              INTEGER PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE COLLATE NOCASE,
    description     TEXT NOT NULL,
    kind            TEXT NOT NULL CHECK (kind IN ('porcentaje', 'monto')),
    value           INTEGER NOT NULL CHECK (value > 0),
    min_total_cents INTEGER NOT NULL DEFAULT 0,
    starts_on       TEXT NOT NULL,
    ends_on         TEXT NOT NULL,
    max_uses        INTEGER NOT NULL DEFAULT 0,    -- 0: sin límite
    public          INTEGER NOT NULL DEFAULT 0,
    visible         INTEGER NOT NULL DEFAULT 1
) STRICT;

CREATE TABLE closures (
    id     INTEGER PRIMARY KEY,
    date   TEXT NOT NULL UNIQUE,
    reason TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE reservations (
    id             INTEGER PRIMARY KEY,
    code           TEXT NOT NULL UNIQUE,
    user_id        INTEGER REFERENCES users (id) ON DELETE SET NULL,
    name           TEXT NOT NULL,
    email          TEXT NOT NULL,
    phone          TEXT NOT NULL,
    date           TEXT NOT NULL,
    start_min      INTEGER NOT NULL,
    end_min        INTEGER NOT NULL,
    party          INTEGER NOT NULL CHECK (party > 0),
    zone_id        INTEGER NOT NULL REFERENCES zones (id),
    experience_id  INTEGER NOT NULL REFERENCES experiences (id),
    notes          TEXT NOT NULL DEFAULT '',
    season_name    TEXT NOT NULL DEFAULT '',
    subtotal_cents INTEGER NOT NULL,
    discount_cents INTEGER NOT NULL DEFAULT 0,
    total_cents    INTEGER NOT NULL,
    coupon_id      INTEGER REFERENCES coupons (id) ON DELETE SET NULL,
    status         TEXT NOT NULL CHECK (status IN ('pendiente', 'confirmada', 'sentada', 'completada', 'cancelada', 'no_vino')),
    payment        TEXT NOT NULL CHECK (payment IN ('en_casa', 'pendiente', 'pagado', 'reembolso', 'reembolsado')),
    payment_ref    TEXT NOT NULL DEFAULT '',
    hold_until     INTEGER NOT NULL DEFAULT 0,      -- mientras se paga en línea
    created_at     INTEGER NOT NULL
) STRICT;
CREATE INDEX reservations_date ON reservations (date, status);
CREATE INDEX reservations_user ON reservations (user_id);
CREATE INDEX reservations_email ON reservations (email COLLATE NOCASE);

CREATE TABLE reservation_items (
    reservation_id INTEGER NOT NULL REFERENCES reservations (id) ON DELETE CASCADE,
    burger_id      INTEGER NOT NULL REFERENCES burgers (id),
    quantity       INTEGER NOT NULL CHECK (quantity > 0),
    unit_cents     INTEGER NOT NULL,
    PRIMARY KEY (reservation_id, burger_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE media (
    id       INTEGER PRIMARY KEY,
    kind     TEXT NOT NULL CHECK (kind IN ('foto', 'video')),
    file     TEXT NOT NULL UNIQUE,
    poster   TEXT NOT NULL DEFAULT '',
    alt      TEXT NOT NULL,
    credit   TEXT NOT NULL DEFAULT '',
    width    INTEGER NOT NULL DEFAULT 4,
    height   INTEGER NOT NULL DEFAULT 5,
    uploaded INTEGER NOT NULL DEFAULT 0,
    visible  INTEGER NOT NULL DEFAULT 1,
    position INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE reviews (
    id             INTEGER PRIMARY KEY,
    reservation_id INTEGER UNIQUE REFERENCES reservations (id) ON DELETE SET NULL,
    name           TEXT NOT NULL,
    rating         INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 5),
    body           TEXT NOT NULL,
    sample         INTEGER NOT NULL DEFAULT 0,     -- texto de muestra, no de un cliente
    visible        INTEGER NOT NULL DEFAULT 0,
    created_at     INTEGER NOT NULL
) STRICT;

CREATE TABLE outbox (
    id         INTEGER PRIMARY KEY,
    recipient  TEXT NOT NULL,
    subject    TEXT NOT NULL,
    body       TEXT NOT NULL,
    attempts   INTEGER NOT NULL DEFAULT 0,
    next_at    INTEGER NOT NULL,
    sent_at    INTEGER
) STRICT;
CREATE INDEX outbox_pending ON outbox (next_at) WHERE sent_at IS NULL;

-- La pasarela puede avisar dos veces del mismo pago.
CREATE TABLE payment_events (
    id          TEXT PRIMARY KEY,
    received_at INTEGER NOT NULL
) STRICT;
