import { $, $$, quieto, tactil } from "./dom";
import { gsap } from "./movimiento";

/** Un punto de cheddar que sigue al cursor real, que nunca se oculta. */
export function cursor() {
  if (quieto || tactil) return;
  const dot = $(".cursor");
  const label = dot?.firstElementChild as HTMLElement | null;
  if (!dot || !label) return;
  const [x, y] = [gsap.quickTo(dot, "x", { duration: 0.35, ease: "power3" }), gsap.quickTo(dot, "y", { duration: 0.35, ease: "power3" })];
  addEventListener("pointermove", (event) => {
    document.documentElement.classList.add("con-cursor");
    x(event.clientX);
    y(event.clientY);
    const over = event.target as Element | null;
    const says = over?.closest<HTMLElement>("[data-cursor]")?.dataset.cursor ?? "";
    label.textContent = says;
    dot.classList.toggle("dice", Boolean(says));
    dot.classList.toggle("sobre", !says && Boolean(over?.closest("a, button, label, summary, input, select")));
    dot.classList.toggle("fuera", Boolean(over?.closest("dialog, .mapa, .panel, input, textarea")));
  }, { passive: true });
  document.documentElement.addEventListener("pointerleave", () => dot.classList.add("fuera"));
}

/** Botones que se dejan atraer un poco. */
export function imanes() {
  if (quieto || tactil) return;
  for (const element of $$("[data-iman]")) {
    const [x, y] = [gsap.quickTo(element, "x", { duration: 0.6, ease: "elastic.out(1, 0.45)" }), gsap.quickTo(element, "y", { duration: 0.6, ease: "elastic.out(1, 0.45)" })];
    element.addEventListener("pointermove", (event) => {
      const box = element.getBoundingClientRect();
      x((event.clientX - box.left - box.width / 2) * 0.28);
      y((event.clientY - box.top - box.height / 2) * 0.4);
    });
    element.addEventListener("pointerleave", () => { x(0); y(0); });
  }
}
