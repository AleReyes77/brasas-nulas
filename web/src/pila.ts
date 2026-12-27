/** La pila lateral: cada capítulo leído pone su capa. */
import { $, $$ } from "./base/dom";
import { ScrollTrigger } from "./base/movimiento";

export function pila() {
  const stack = $("[data-pila]");
  if (!stack) return;
  const links = $$<HTMLAnchorElement>("a", stack);
  const sections = links.map((link) => $(link.hash)!);
  const mark = (current: number) => links.forEach((link, index) => {
    link.classList.toggle("pasada", index <= current);
    link.classList.toggle("aqui", index === current);
    if (index === current) link.setAttribute("aria-current", "true");
    else link.removeAttribute("aria-current");
  });
  sections.forEach((section, index) => ScrollTrigger.create({
    trigger: section, start: "top 50%", end: "bottom 50%",
    onToggle: ({ isActive }) => { if (isActive) mark(index); },
    onLeaveBack: () => { if (index === 0) mark(-1); },
  }));
  ScrollTrigger.create({ trigger: sections[0]!, start: "top 70%", endTrigger: "#preguntas", end: "top 40%", onToggle: ({ isActive }) => stack.classList.toggle("se-ve", isActive) });
}
