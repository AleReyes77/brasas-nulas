/** Las experiencias pasan de lado, y cada foto se arma en rebanadas. */
import { $, $$, limita, quieto, suave } from "../base/dom";
import { gsap, ScrollTrigger } from "../base/movimiento";

const REBANADAS = 9;

function rebana(frame: HTMLElement) {
  const image = $<HTMLImageElement>("img", frame);
  if (!image) return [];
  const slices = document.createElement("div");
  slices.className = "rebanadas";
  for (let index = 0; index < REBANADAS; index++) {
    const slice = document.createElement("i");
    const copy = image.cloneNode() as HTMLImageElement;
    copy.alt = "";
    copy.loading = "eager";
    Object.assign(copy.style, { width: `${REBANADAS * 100}%`, left: `${-index * 100}%`, objectFit: "cover" });
    slice.append(copy);
    slices.append(slice);
  }
  image.replaceWith(slices);
  return [...slices.children] as HTMLElement[];
}

export function experiencias() {
  const track = $("[data-carril]");
  const section = track?.closest<HTMLElement>(".experiencias");
  if (!track || !section || quieto) return;
  let distance = 0;
  const cards = $$(".experiencia", track).map((card) => {
    const slices = rebana($("[data-rebanar]", card)!);
    return { card, slices, set: slices.map((slice) => gsap.quickSetter(slice, "yPercent")), text: $$(".experiencia__texto > *", card), left: 0, width: 0, shown: false };
  });
  const measure = () => {
    distance = track.scrollWidth - innerWidth;
    section.style.height = `${innerHeight + distance}px`;
    for (const item of cards) [item.left, item.width] = [item.card.offsetLeft, item.card.offsetWidth];
  };
  measure();
  ScrollTrigger.addEventListener("refreshInit", measure);
  for (const { text } of cards) gsap.set(text, { opacity: 0, y: 46 });

  const draw = (progress: number) => {
    const x = -progress * distance;
    gsap.set(track, { x });
    for (const item of cards) {
      const left = item.left + x;
      const enter = 1 - limita((innerWidth - left) / (innerWidth * 0.62));
      const leave = limita(-(left + item.width * 0.42) / (innerWidth * 0.4));
      item.set.forEach((set, index) => {
        const side = index % 2 ? 1 : -1;
        const late = suave(0, 1, limita(enter * 1.5 - (1 - index / REBANADAS) * 0.5));
        const gone = limita(leave * 1.6 - (index / REBANADAS) * 0.6);
        set(side * (late * 104 - gone * gone * 104));
      });
      const shown = left < innerWidth * 0.62 && left + item.width > innerWidth * 0.22;
      if (shown !== item.shown) {
        item.shown = shown;
        gsap.to(item.text, shown ? { opacity: 1, y: 0, duration: 0.8, ease: "expo.out", stagger: 0.06, overwrite: true } : { opacity: 0, y: left > 0 ? 46 : -46, duration: 0.35, overwrite: true });
      }
    }
  };
  ScrollTrigger.create({ trigger: section, start: "top top", end: "bottom bottom", scrub: 0.5, animation: gsap.fromTo({ p: 0 }, { p: 0 }, { p: 1, ease: "none", onUpdate() { draw((this.targets()[0] as { p: number }).p); } }) });
  draw(0);

  // El teclado también recorre el carril.
  track.addEventListener("focusin", (event) => {
    const item = cards.find(({ card }) => card.contains(event.target as Node));
    if (item) scrollTo({ top: section.offsetTop + limita((item.left - innerWidth * 0.1) / distance) * distance });
  });
}
