/** El queso se derrite: las letras gotean al irse, y el cupón viaja a la reserva. */
import { $, $$, quieto } from "../base/dom";
import { letras } from "../base/golpe";
import { gsap, ve } from "../base/movimiento";
import { suena } from "../base/sonido";

export function temporada() {
  const section = $("#temporada");
  if (!section) return;
  for (const coupon of $$<HTMLButtonElement>("[data-cupon]", section)) {
    coupon.addEventListener("click", () => {
      const field = $<HTMLInputElement>('[data-reserva] [name="coupon"]');
      if (!field) return;
      field.value = coupon.dataset.cupon!;
      field.dispatchEvent(new Event("change", { bubbles: true }));
      $("[data-cupon-texto]", coupon)!.textContent = "Ya está en tu reserva";
      suena("hierro", 0.35);
      ve($("[data-reserva]")!);
    });
  }
  if (quieto) return;
  const word = $(".capitulo__capa", section)!;
  const drops = [2.4, 3.7, 1.9, 4.3, 2.8];
  gsap.timeline({ scrollTrigger: { trigger: section, start: "30% top", end: "bottom bottom", scrub: 0.5 } })
    .fromTo(letras(word), { scaleY: 1 }, { scaleY: (index: number) => drops[index % drops.length]!, transformOrigin: "50% 0%", ease: "power2.in", duration: 0.6, immediateRender: false }, 0.3)
    .fromTo($(".temporada__texto", section), { y: 0, opacity: 1 }, { y: 160, opacity: 0, ease: "power2.in", duration: 0.34, immediateRender: false }, 0)
    .fromTo($$(".cupon", section), { y: 0, rotate: 0 }, { y: 260, rotate: 7, opacity: 0, ease: "power2.in", duration: 0.34, immediateRender: false }, 0.08);
  gsap.from($$(".temporada__fechas li, .temporada__texto > p", section), { opacity: 0, x: -70, stagger: 0.07, duration: 0.9, ease: "expo.out", scrollTrigger: { trigger: section, start: "top 30%", toggleActions: "play none none reverse" } });
  gsap.from($$(".cupon", section), { scale: 0, duration: 1.1, ease: "back.out(1.5)", scrollTrigger: { trigger: section, start: "top 30%", toggleActions: "play none none reverse" } });
}
