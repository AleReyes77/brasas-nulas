/**
 * Guarda el sitio como archivos en `vista/`, para verlo con Go Live:
 *
 *   npm run vista
 *
 * Go Live solo sirve archivos, no ejecuta Rust. Aquí se arranca el servidor un
 * momento, con una base vacía en memoria, y se guarda lo que responde.
 */
import { spawn } from "node:child_process";
import { cp, mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

const OUT = "vista";
const BASE = "http://127.0.0.1:5579";

const server = spawn(join("target/debug", process.platform === "win32" ? "brasas-nulas.exe" : "brasas-nulas"), {
  stdio: ["ignore", "ignore", "inherit"],
  env: { ...process.env, APP_ENV: "development", HOST: "127.0.0.1", PORT: "5579", BASE_URL: BASE, DATABASE_URL: "sqlite::memory:", REDIS_URL: "", RUST_LOG: "error" },
});

const json = async (path) => (await fetch(BASE + path)).json();

/** Una página, tal como la recibe quien llega al sitio por primera vez. */
async function page(path) {
  const response = await fetch(BASE + path, { headers: { "sec-fetch-site": "none" } });
  if (!response.ok) throw new Error(`${path} respondió ${response.status}`);
  return (await response.text()).replace("<body ", "<body data-vista ");
}

/** Las horas de cada día de la semana: vale el primer día abierto de los que vienen. */
async function week(experience, party) {
  const days = await json(`/api/calendario?party=${party}&experience=${experience}`);
  const hours = Array.from({ length: 7 }, () => []);
  for (const { date, state } of days.slice(1)) {
    const day = new Date(`${date}T12:00`).getDay();
    if (state === "abierto" && !hours[day].length) hours[day] = await json(`/api/horas?date=${date}&party=${party}&experience=${experience}`);
  }
  return [experience, hours];
}

try {
  for (let tries = 0; !(await fetch(`${BASE}/health/ready`).catch(() => null))?.ok; tries++) {
    if (tries > 80 || server.exitCode !== null) throw new Error("el servidor no arrancó");
    await new Promise((done) => setTimeout(done, 100));
  }
  await rm(OUT, { recursive: true, force: true });
  const home = await page("/");
  const burgers = await json("/api/carta");
  const paths = ["/", "/carta", "/privacidad", "/cuenta", ...burgers.map(({ slug }) => `/hamburguesas/${slug}`)];
  await Promise.all(paths.map(async (path) => {
    await mkdir(join(OUT, path), { recursive: true });
    await writeFile(join(OUT, path, "index.html"), path === "/" ? home : await page(path));
  }));

  // El formulario de la copia lee de aquí lo que en el sitio completo responde el servidor.
  const experiences = [...home.matchAll(/name="experience" value="([^"]+)" data-min="(\d+)"/g)].map(([, slug, min]) => ({ slug, party: Math.max(2, Number(min)) }));
  const date = (await json("/api/calendario?party=2&experience=" + experiences[0].slug)).find((day) => day.state === "abierto").date;
  const prices = {};
  for (const { slug, party } of experiences) {
    const quote = await fetch(`${BASE}/api/cotizar`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ date, party, experience: slug, items: [], coupon: "" }) }).then((response) => response.json());
    prices[slug] = { name: quote.lines?.[0]?.name ?? "", price_cents: quote.lines?.[0]?.unit_cents ?? 0 };
  }
  await writeFile(join(OUT, "horario.json"), JSON.stringify({ horas: Object.fromEntries(await Promise.all(experiences.map(({ slug, party }) => week(slug, party)))), carta: burgers, precios: prices }));
  await Promise.all([cp("dist", join(OUT, "build"), { recursive: true }), cp("static", join(OUT, "static"), { recursive: true })]);
  console.log("Vista lista. En VS Code, pulsa Go Live.");
} finally {
  server.kill();
}
