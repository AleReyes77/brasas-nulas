/** Las lonjas: entran por lados contrarios y traen su foto pegada al cursor. */
import { $$, quieto, tactil } from "../base/dom";
import { gsap } from "../base/movimiento";

export function carta() {
  if (quieto) return;
  $$(".lonja").forEach((row, index) => {
    const side = index % 2 ? 1 : -1;
    gsap.fromTo(row, { xPercent: side * 34, skewX: side * -16, scaleY: 0.4, opacity: 0 }, {
      xPercent: 0, skewX: 0, scaleY: 1, opacity: 1, ease: "back.out(1.3)",
      scrollTrigger: { trigger: row, start: "top 102%", end: "top 70%", scrub: 0.5 },
    });
    gsap.fromTo(row, { xPercent: 0, opacity: 1 }, {
      xPercent: side * -22, opacity: 0, ease: "power2.in", immediateRender: false,
      scrollTrigger: { trigger: row, start: "bottom 20%", end: "bottom -2%", scrub: true },
    });
  });
  if (tactil) return;

  const photo = document.createElement("img");
  photo.className = "lonja__foto";
  photo.alt = "";
  document.body.append(photo);
  gsap.set(photo, { xPercent: -50, yPercent: -112, clipPath: "inset(50% 0 50% 0)" });
  const [x, y, skew] = [gsap.quickTo(photo, "x", { duration: 0.55, ease: "power3" }), gsap.quickTo(photo, "y", { duration: 0.55, ease: "power3" }), gsap.quickTo(photo, "skewX", { duration: 0.4, ease: "power2" })];
  let last = 0;
  const straighten = gsap.delayedCall(0.12, () => skew(0)).pause();
  const lists = $$("[data-lonjas]");
  for (const list of lists) {
    list.addEventListener("pointermove", (event) => {
      x(Math.min(event.clientX + innerWidth * 0.17, innerWidth * 0.8));
      y(Math.max(event.clientY, innerHeight * 0.42));
      skew(Math.max(-16, Math.min(16, (event.clientX - last) * -0.9)));
      last = event.clientX;
      straighten.restart(true);
    });
    list.addEventListener("pointerleave", () => hide());
  }
  const hide = () => gsap.to(photo, { opacity: 0, clipPath: "inset(50% 0 50% 0)", duration: 0.35, ease: "power2.in", overwrite: "auto" });
  for (const row of $$(".lonja[data-foto]")) {
    row.addEventListener("pointerenter", () => {
      photo.src = row.dataset.foto!;
      gsap.fromTo(photo, { clipPath: "inset(48% 0 48% 0)" }, { opacity: 1, clipPath: "inset(0% 0 0% 0)", duration: 0.65, ease: "expo.out", overwrite: "auto" });
    });
  }
  for (const row of $$(".lonja:not([data-foto])")) row.addEventListener("pointerenter", hide);
  addEventListener("scroll", () => { if (photo.style.opacity !== "0" && !lists.some((list) => list.matches(":hover"))) hide(); }, { passive: true });
}
