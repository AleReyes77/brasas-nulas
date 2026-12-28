# Brasas Nulas

Sitio de una hamburguesería ficticia de Managua. La página es una hamburguesa: la portada la abre en nueve capas, cada capítulo es una de ellas y al final se arma otra vez para reservar mesa. Tiene carta con precios por temporada, hamburguesas contadas por día, reservas en tiempo real, cuentas de cliente y un panel para el personal.

**Rust** (Axum, SQLite, Askama) · **TypeScript** (Three.js, GSAP, Lenis) · **Redis**, **Nginx** y **Docker** para publicarlo

![Las nueve capas de una hamburguesa abiertas en el aire entre dos manos](static/img/compartir.webp)

Todo lo que se mueve son fotos, videos y escaneos reales. El restaurante, sus precios y sus opiniones son inventados.

## Abrirlo

En VS Code: abre esta carpeta y pulsa **F5**. Compila todo, arranca el servidor y abre el navegador. La primera vez tarda unos minutos.

Desde la terminal:

```sh
npm install   # solo la primera vez
npm start     # http://127.0.0.1:5570
```

Hace falta [Rust](https://rustup.rs) y [Node.js](https://nodejs.org) 22 o posterior. La base de datos se crea sola en `data/`, con la carta, las experiencias y las temporadas ya puestas.

### El panel

Está en `/admin`. En desarrollo, la terminal muestra el correo y una clave nueva en cada arranque. Desde ahí se puede:

- ver las reservas de cada día, sentar, completar o cancelar, y buscar a cualquier cliente
- cambiar precios, cantidades por día, platos, experiencias y zonas
- crear temporadas con otro precio, cupones y días cerrados
- subir y ordenar las fotos y videos de la galería
- aprobar opiniones

### Verlo con Go Live

Go Live solo sirve archivos: no ejecuta Rust. Este comando guarda en `vista/` una copia del sitio, y la configuración de VS Code ya la abre:

```sh
npm run vista   # después, botón Go Live
```

En esa copia se ve y se mueve todo, pero las reservas no se guardan y no hay panel ni cuentas. Al cambiar el código hay que repetir el comando.

## Dónde está cada cosa

| Carpeta | Contenido |
| --- | --- |
| `src/domain/` | Reglas de la casa: precios, calendario, cupos y validación. No sabe nada de web ni de base de datos |
| `src/store/` | Consultas a SQLite |
| `src/services/` | Redis, correos, pagos y archivos |
| `src/http/` | Páginas, API, panel, seguridad y límites |
| `migrations/` | Las tablas y el contenido inicial |
| `templates/` | HTML de cada página |
| `web/src/mundo/` | La escena 3D: capas, escaneos, vuelta filmada, fondos y sombreadores |
| `web/src/capitulos/` | El movimiento de cada sección |
| `web/src/reserva/` | Calendario, horas y comanda |
| `web/css/` | Estilos |
| `static/` | Fotos, videos, modelos, sonidos y tipografías |
| `tests/` | Pruebas de extremo a extremo |

La carta, los precios y las fechas se cambian desde el panel. Los textos del sitio están en `templates/`.

## Comandos

| Comando | Qué hace |
| --- | --- |
| `npm start` | Compila la interfaz y arranca el servidor |
| `npm run vista` | Guarda una copia en `vista/` para Go Live |
| `npm run watch` | Recompila la interfaz al guardar; se usa junto al servidor |
| `npm test` | Pruebas de Rust |
| `npm run lint` | Análisis con Clippy |
| `npm run typecheck` | Revisa los tipos de TypeScript |

## Cómo se evita vender dos veces lo mismo

Cada zona tiene un número de puestos y cada hamburguesa, una cantidad por día. Las dos cuentas se revisan y se descuentan dentro de la misma transacción: si dos personas piden la última mesa o la última Doble Costra a la vez, una entra y la otra recibe lo que queda. El precio siempre lo calcula el servidor. Cuando algo cambia, las páginas abiertas se enteran al momento por una conexión en vivo.

## Publicarlo

Con Docker sale completo, con Nginx delante y Redis al lado:

```sh
ADMIN_PASSWORD=... BASE_URL=https://tu-dominio.com docker compose up --build -d
```

La clave del panel debe tener 16 caracteres o más. Nginx escucha en el puerto 80; el certificado de HTTPS se agrega ahí o en el balanceador que tengas delante.

Opcionales, en variables de entorno o en `.env` (están todas en [.env.example](.env.example)):

- `STRIPE_SECRET_KEY` y `STRIPE_WEBHOOK_SECRET`: pago por adelantado. Sin ellas, todo se paga en la casa.
- `SMTP_URL`: correos de confirmación.
- `CONTACT_PHONE` y las redes sociales, para el pie.

SQLite sirve bien para un restaurante en un solo servidor. Para varios a la vez habría que pasar `src/store/` a PostgreSQL.

## Más

- [Diseño](docs/diseno.md)
- [Créditos de fotos, videos, sonidos y modelos](docs/creditos.md)

## Licencia

© 2026 Alejandro Reyes. Todos los derechos reservados; el detalle está en [LICENSE](LICENSE). Las fotos, los clips, los modelos, las tipografías y las bibliotecas conservan la licencia de sus autores.
