/** Une la escena con los capítulos de la página principal. */
import { $, $$, alAcercarse, quieto } from "./base/dom";
import { aplasta } from "./base/golpe";
import { gsap, lenis, ScrollTrigger } from "./base/movimiento";
import { suena } from "./base/sonido";
import { anatomia } from "./capitulos/anatomia";
import { aparece } from "./capitulos/aparece";
import { carta } from "./capitulos/carta";
import { casa } from "./capitulos/casa";
import { experiencias } from "./capitulos/experiencias";
import { galeria } from "./capitulos/galeria";
import { hamburguesas } from "./capitulos/hamburguesas";
import { opiniones } from "./capitulos/opiniones";
import { reservas } from "./capitulos/reservas";
import { temporada } from "./capitulos/temporada";
import { ubicacion } from "./capitulos/ubicacion";
import type { carga } from "./carga";
import { Mundo, puedeMundo } from "./mundo/mundo";
import { pila } from "./pila";
import { reserva } from "./reserva/reserva";

/** Sin WebGL, cada capítulo muestra su propio video. */
function videos() {
  for (const video of $$<HTMLVideoElement>(".fondo video")) {
    const source = innerHeight > innerWidth && video.dataset.videoVertical ? video.dataset.videoVertical : video.dataset.video;
    alAcercarse(video, () => { video.src = `${source}.mp4`; }, "50%");
    new IntersectionObserver(([entry]) => { void (entry?.isIntersecting ? video.play().catch(() => undefined) : video.pause()); }).observe(video);
  }
}

function pausa(mundo: Mundo | null) {
  const button = $("[data-pausa]");
  if (!button) return;
  if (quieto) { button.hidden = true; return; }
  button.addEventListener("click", () => {
    const stop = button.getAttribute("aria-pressed") !== "true";
    button.setAttribute("aria-pressed", String(stop));
    button.textContent = stop ? "Seguir el movimiento" : "Pausar el movimiento";
    document.documentElement.classList.toggle("pausado", stop);
    mundo?.detiene(stop);
    if (!mundo) for (const video of $$<HTMLVideoElement>(".fondo video")) void (stop ? video.pause() : video.play().catch(() => undefined));
  });
}

export async function portada(curtain: ReturnType<typeof carga>) {
  lenis?.stop();
  const mundo = !quieto && puedeMundo() ? new Mundo($<HTMLCanvasElement>("[data-mundo]")!) : null;
  if (mundo) document.documentElement.classList.add("con-mundo");
  else if (!quieto) videos();

  experiencias();
  anatomia(mundo);
  casa();
  opiniones();
  carta();
  temporada();
  hamburguesas(mundo);
  galeria();
  ubicacion();
  reservas(mundo);
  reserva();
  aparece();
  pila();
  pausa(mundo);

  if (mundo) {
    const bar = $(".barra")!;
    let tone = "";
    gsap.ticker.add(() => {
      const { id, claro } = mundo.tono;
      if (id === tone) return;
      tone = id;
      bar.style.setProperty("--barra-tinta", claro ? "#1a0f0a" : "#f3e3c3");
      bar.style.setProperty("--barra-fondo", claro ? (id === "casa" ? "#d9bd8c" : "#f2a516") : "#1a0f0a");
    });
  }

  // La espera tiene un tope: con una red lenta se entra igual y lo demás llega después.
  const limit = new Promise((done) => setTimeout(done, 6500));
  await Promise.race([Promise.all([document.fonts.ready, mundo?.primera(curtain.paso)]), limit]);
  mundo?.empieza();
  ScrollTrigger.refresh();
  // Quien viene de otra página a una sección llega con el telón todavía abajo.
  const target = location.hash.length > 1 && document.getElementById(location.hash.slice(1));
  if (target) {
    const place = target.querySelector<HTMLElement>("[data-llegada]") ?? target;
    if (lenis) lenis.scrollTo(place, { immediate: true, force: true });
    else place.scrollIntoView();
    ScrollTrigger.update();
  }
  await curtain.termina();
  lenis?.start();

  const names = $$(".portada [data-golpe]");
  if (!quieto) {
    names.forEach((name, index) => aplasta(name, index * 0.22));
    gsap.from($$(".portada__que, .portada__texto > p, .portada__pie"), { y: 50, opacity: 0, duration: 1.1, delay: 0.55, stagger: 0.09, ease: "expo.out" });
    suena("llama", 0.4);
    // Al bajar, la carne de la portada se prensa.
    const line = gsap.timeline({ scrollTrigger: { trigger: "#portada", start: "top top", end: "bottom 60%", scrub: 0.4 } });
    line.fromTo($(".portada__nombre"), { scaleY: 1 }, { scaleY: 0.12, transformOrigin: "0 100%", ease: "power1.in", immediateRender: false }, 0)
      .fromTo($(".portada__texto"), { opacity: 1 }, { opacity: 0, ease: "power3.in", immediateRender: false }, 0.2);
  }
}
