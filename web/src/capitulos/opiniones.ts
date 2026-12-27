/** Las opiniones giran en un aro, como la cebolla cortada. */
import { $, $$, limita, quieto } from "../base/dom";
import { gsap } from "../base/movimiento";

export function opiniones() {
  const ring = $("[data-aros]");
  if (!ring || quieto) return;
  const quotes = $$(".opinion", ring);
  const step = 62;
  const draw = (turn: number) => {
    const radius = Math.max(innerWidth * 0.62, 460);
    quotes.forEach((quote, index) => {
      const angle = index * step - turn;
      const near = 1 - limita(Math.abs(angle) / 70);
      quote.style.transform = `translateZ(${-radius}px) rotateY(${angle}deg) rotateZ(${angle * 0.16}deg) translateZ(${radius}px)`;
      quote.style.opacity = String(near * near);
      quote.style.visibility = near > 0.01 ? "visible" : "hidden";
    });
  };
  const state = { turn: -70 };
  draw(state.turn);
  gsap.timeline({ defaults: { ease: "none" }, scrollTrigger: { trigger: "#opiniones", start: "top 40%", end: "bottom 72%", scrub: 0.7 } })
    .to(state, { turn: (quotes.length - 1) * step + 70, onUpdate: () => draw(state.turn) });
}
