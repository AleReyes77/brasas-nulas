/** Un muro curvo visto desde adentro: se arrastra, sigue solo y se abre cada foto. */
import { $, $$, alAcercarse, limita, quieto } from "../base/dom";
import { gsap, ScrollTrigger } from "../base/movimiento";

export function galeria() {
  const wall = $("[data-muro]");
  const board = $("[data-muro-pared]");
  if (!wall || !board) return;
  const items = $$("li", board).map((item, index) => ({ item, row: index % 2, ratio: Number(item.dataset.ancho) / Number(item.dataset.alto) || 1.5, angle: 0, video: $<HTMLVideoElement>("video", item) }));
  for (const { video } of items) if (video) alAcercarse(wall, () => { video.src = video.dataset.archivo ?? `${video.dataset.video}.mp4`; });
  visor(board, () => moved);
  let moved = false;
  if (quieto) {
    for (const { item, ratio } of items) item.style.aspectRatio = String(ratio);
    return;
  }

  let radius = 1000;
  /** Vuelta completa de cada fila, en grados. */
  const spans = [180, 180];
  const state = { scroll: 0, drag: 0, speed: 0, angle: 0 };
  // Una copia de cada foto cierra el aro; de los videos se repite solo su imagen.
  const copies = items.map((entry) => {
    const item = entry.item.cloneNode(true) as HTMLElement;
    item.ariaHidden = "true";
    $("button", item)!.tabIndex = -1;
    const video = $<HTMLVideoElement>("video", item);
    if (video?.poster) video.replaceWith(Object.assign(new Image(), { src: video.poster, alt: "", loading: "lazy" }));
    return { ...entry, item, video: null };
  });
  board.append(...copies.map(({ item }) => item));
  const tiles = [...items, ...copies].map((entry) => ({ ...entry, paint: entry.video && lienzo(entry.video), y: 0, placed: Number.NaN }));
  /** Hasta qué ángulo alcanza a verse algo del muro, en grados. */
  let reach = 60;

  const measure = () => {
    const height = wall.clientHeight * 0.47;
    radius = Math.max(innerWidth * 0.78, 620);
    const camera = Number.parseFloat(getComputedStyle(wall).perspective) || 1100;
    reach = Math.atan(innerWidth / 2 / camera) * 57.3 + ((height * 1.7) / 2 / radius) * 57.3 + 4;
    const lengths = [0, 0];
    for (const entry of tiles) {
      const width = height * limita(entry.ratio, 0.72, 1.7);
      entry.angle = ((lengths[entry.row]! + width / 2) / radius) * 57.3;
      entry.y = (entry.row ? 1 : -1) * (height / 2 + 8);
      entry.placed = Number.NaN;
      lengths[entry.row]! += width + 16;
      Object.assign(entry.item.style, { width: `${width}px`, height: `${height}px`, margin: `${-height / 2}px 0 0 ${-width / 2}px` });
    }
    lengths.forEach((length, row) => { spans[row] = (length / radius) * 57.3; });
  };
  measure();
  ScrollTrigger.addEventListener("refreshInit", measure);

  let near = false;
  new IntersectionObserver(([entry]) => {
    near = Boolean(entry?.isIntersecting);
    if (!near) for (const { video } of items) video?.pause();
  }).observe(wall);
  ScrollTrigger.create({ trigger: "#galeria", start: "top bottom", end: "bottom top", onUpdate: ({ progress }) => { state.scroll = progress; } });

  let held = false;
  gsap.ticker.add((_, ms) => {
    if (!near) return;
    if (!held) {
      state.drag += state.speed;
      state.speed *= Math.exp(-ms / 420);
      // Nunca se queda quieto del todo.
      if (!document.documentElement.classList.contains("pausado")) state.drag += Math.min(ms, 60) * 0.0016;
    }
    state.angle += (state.scroll * 80 + state.drag - state.angle) * (1 - Math.exp(-ms / 130));
    board.style.transform = `translateZ(${radius * 0.94}px) rotateX(${-2 * state.speed}deg) rotateY(${state.angle}deg)`;
    for (const entry of tiles) {
      const span = spans[entry.row]!;
      // Lo que sale por un lado vuelve a entrar por el otro.
      const turns = Math.round((state.angle - entry.angle) / span);
      const angle = entry.angle + turns * span;
      if (angle !== entry.placed) {
        entry.placed = angle;
        entry.item.style.transform = `rotateY(${-angle}deg) translate3d(0, ${entry.y}px, ${-radius}px)`;
      }
      const seen = Math.abs(angle - state.angle) < reach;
      entry.item.style.visibility = seen ? "" : "hidden";
      const { video } = entry;
      if (video?.src && seen === video.paused) void (seen ? video.play().catch(() => undefined) : video.pause());
      if (seen) entry.paint?.();
    }
  });

  let [start, last] = [0, 0];
  wall.addEventListener("pointerdown", (event) => {
    if (event.button) return;
    held = true;
    moved = false;
    start = last = event.clientX;
  });
  addEventListener("pointermove", (event) => {
    if (!held) return;
    const delta = ((event.clientX - last) / radius) * -57.3 * 1.15;
    last = event.clientX;
    state.drag += delta;
    state.speed = delta;
    if (Math.abs(event.clientX - start) > 7) moved = true;
  }, { passive: true });
  for (const name of ["pointerup", "pointercancel"]) addEventListener(name, () => { held = false; });
  wall.addEventListener("dragstart", (event) => event.preventDefault());
  wall.addEventListener("keydown", (event) => {
    const side = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!side) return;
    event.preventDefault();
    state.speed = side * 1.7;
  });
  // Al recorrer con el tabulador, el muro gira hasta la foto.
  board.addEventListener("focusin", (event) => {
    const entry = items.find(({ item }) => item.contains(event.target as Node));
    if (entry && (event.target as Element).matches(":focus-visible")) state.drag = entry.angle - state.scroll * 80;
  });
}

/**
 * Un video en una pared inclinada obliga al navegador a componerlo aparte en
 * cada cuadro. Se copia a un lienzo pequeño, 15 veces por segundo.
 */
function lienzo(video: HTMLVideoElement) {
  const canvas = document.createElement("canvas");
  const pen = canvas.getContext("2d", { alpha: false })!;
  const draw = (source: HTMLVideoElement | HTMLImageElement, width: number, height: number) => {
    if (canvas.width !== 640) Object.assign(canvas, { width: 640, height: Math.round((640 * height) / width) });
    pen.drawImage(source, 0, 0, canvas.width, canvas.height);
  };
  let drawn = 0;
  if (video.poster) {
    const poster = Object.assign(new Image(), { src: video.poster });
    poster.onload = () => { if (!drawn) draw(poster, poster.naturalWidth, poster.naturalHeight); };
  }
  video.replaceWith(canvas);
  return () => {
    const now = performance.now();
    if (now - drawn < 64 || video.readyState < 2) return;
    drawn = now;
    draw(video, video.videoWidth, video.videoHeight);
  };
}

function visor(board: HTMLElement, dragged: () => boolean) {
  const dialog = $<HTMLDialogElement>("[data-visor]");
  if (!dialog) return;
  const frame = $("[data-visor-marco]", dialog)!;
  board.addEventListener("click", (event) => {
    if (dragged()) return;
    // El muro gira entre que se aprieta y se suelta: vale la foto que está bajo el cursor.
    const button = [event.target as Element, ...document.elementsFromPoint(event.clientX, event.clientY)].map((element) => element.closest<HTMLElement>("[data-abrir]")).find(Boolean);
    if (!button) return;
    const source = button.dataset.abrir!;
    const alt = button.getAttribute("aria-label") ?? "";
    let content: HTMLElement;
    if (button.dataset.tipo === "video") {
      content = Object.assign(document.createElement("video"), { src: /\.\w+$/.test(source) ? source : `${source}.mp4`, loop: true, muted: true, autoplay: !quieto, controls: true, playsInline: true, ariaLabel: alt });
    } else content = Object.assign(new Image(), { src: source, alt });
    frame.replaceChildren(content);
    $("[data-visor-texto]", dialog)!.textContent = alt;
    dialog.showModal();
    if (!quieto) gsap.from(content, { scale: 1.25, opacity: 0, duration: 0.7, ease: "expo.out" });
  });
  dialog.addEventListener("click", (event) => { if (event.target === dialog || event.target === frame) dialog.close(); });
  dialog.addEventListener("close", () => frame.replaceChildren());
}
