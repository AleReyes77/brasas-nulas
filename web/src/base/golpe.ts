/**
 * El gesto del sitio: cada palabra grande entra alta y estrecha, y algo la
 * aplasta hasta dejarla ancha, como la carne contra el hierro.
 */
import { $$, limita, quieto, tactil } from "./dom";
import { gsap, ScrollTrigger } from "./movimiento";

/** Separa en letras sin cambiar lo que lee un lector de pantalla. */
export function letras(element: HTMLElement) {
  if (element.dataset.partida) return $$(".golpe__letra", element);
  const text = element.textContent?.trim() ?? "";
  const shown = document.createElement("span");
  shown.ariaHidden = "true";
  for (const word of text.split(/\s+/)) {
    const box = document.createElement("span");
    box.className = "golpe__palabra";
    for (const letter of word) {
      const span = document.createElement("span");
      span.className = "golpe__letra";
      span.textContent = letter;
      box.append(span);
    }
    shown.append(box, " ");
  }
  const read = document.createElement("span");
  read.className = "solo-lector";
  read.textContent = text;
  element.replaceChildren(read, shown);
  element.dataset.partida = "sí";
  return $$(".golpe__letra", element);
}

export function aplasta(element: HTMLElement, delay = 0) {
  const parts = letras(element);
  const end = getComputedStyle(element).fontStretch;
  return gsap.timeline({ delay })
    .set(element, { opacity: 1 })
    .fromTo(parts, { scaleY: 2.6, fontStretch: "50%", opacity: 0, transformOrigin: "50% 100%" }, { opacity: 1, duration: 0.12, stagger: 0.035 }, 0)
    .to(parts, { scaleY: 0.72, fontStretch: end, duration: 0.42, ease: "power4.in", stagger: 0.035 }, 0)
    .to(parts, { scaleY: 1, duration: 1.1, ease: "elastic.out(1.1, 0.42)", stagger: 0.035 }, 0.42);
}

/** Las letras ceden bajo el cursor. */
function cede(element: HTMLElement) {
  const parts = letras(element).map((letter) => ({ letter, press: gsap.quickTo(letter, "scaleY", { duration: 0.5, ease: "power3" }) }));
  const press = (x: number | null) => {
    for (const { letter, press } of parts) {
      const box = letter.getBoundingClientRect();
      const near = x === null ? 0 : 1 - limita(Math.abs(x - (box.left + box.width / 2)) / (box.height * 0.9));
      press(1 - near * near * 0.45);
    }
  };
  element.addEventListener("pointermove", (event) => press(event.clientX));
  element.addEventListener("pointerleave", () => press(null));
}

/** Cada nombre enorme ocupa el ancho disponible, sin pasarse. */
function ajusta(element: HTMLElement) {
  const text = element.lastElementChild as HTMLElement;
  let ratio = 0;
  const fit = () => {
    element.style.fontSize = "";
    const style = getComputedStyle(element);
    const size = Number.parseFloat(style.fontSize);
    ratio ||= text.getBoundingClientRect().width / size;
    const parent = getComputedStyle(element.parentElement!);
    const room = document.documentElement.clientWidth - Math.max(Number.parseFloat(parent.paddingLeft) + Number.parseFloat(parent.paddingRight), innerWidth * 0.09);
    if (ratio * size > room) element.style.fontSize = `${room / ratio}px`;
  };
  text.style.display = "inline-block";
  fit();
  ScrollTrigger.addEventListener("refreshInit", fit);
}

export function golpes(root: ParentNode = document) {
  for (const element of $$("[data-golpe]", root)) {
    letras(element);
    if (element.matches(".capitulo__capa, .pie__marca")) ajusta(element);
    if (quieto) continue;
    if (!tactil) cede(element);
    // La portada espera a que termine la carga.
    if (element.closest(".portada")) continue;
    gsap.set(element, { opacity: 0 });
    ScrollTrigger.create({ trigger: element, start: "top 92%", once: true, onEnter: () => aplasta(element) });
  }
}

/** Titulares y párrafos: las palabras suben por detrás de un corte. */
export function cortes(root: ParentNode = document) {
  if (quieto) return;
  for (const title of $$(".capitulo h2, .preguntas h2, .anatomia h2, .hoja h2", root)) {
    const text = title.textContent?.trim() ?? "";
    const words = text.split(/[ \n]+/).map((word) => {
      const box = document.createElement("span");
      box.className = "corte";
      const inner = document.createElement("span");
      inner.textContent = word;
      box.append(inner);
      return box;
    });
    title.replaceChildren(...words.flatMap((word, index) => (index ? [" ", word] : [word])));
    gsap.from(words.map((word) => word.firstElementChild), {
      yPercent: 110, rotate: 5, scaleY: 1.7, duration: 1.05, ease: "expo.out", stagger: 0.055,
      scrollTrigger: { trigger: title, start: "top 88%", toggleActions: "play none none reverse" },
    });
  }
}
