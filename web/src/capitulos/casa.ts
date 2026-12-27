/** Las horas del horno: el número se aplasta cuando le toca. */
import { $$, quieto } from "../base/dom";
import { gsap } from "../base/movimiento";

export function casa() {
  if (quieto) return;
  $$(".casa__horas time").forEach((hour, index) => {
    gsap.timeline({ scrollTrigger: { trigger: hour, start: "top bottom", end: "top 42%", scrub: 0.4 } })
      .fromTo(hour, { fontStretch: "50%", scaleY: 1.9, x: index % 2 ? 220 : -220, transformOrigin: index % 2 ? "100% 100%" : "0 100%" }, { fontStretch: "138%", scaleY: 1, x: 0, ease: "power2.out" });
  });
}
