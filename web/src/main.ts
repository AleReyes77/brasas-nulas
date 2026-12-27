import { $, $$, quieto } from "./base/dom";
import { cursor, imanes } from "./base/cursor";
import { cortes, golpes } from "./base/golpe";
import { enlaces, gsap, lenis } from "./base/movimiento";
import { sonido } from "./base/sonido";
import { carga } from "./carga";

document.documentElement.classList.toggle("quieto", quieto);

function barra() {
  const bar = $(".barra");
  if (!bar) return;
  let last = scrollY;
  addEventListener("scroll", () => {
    // Se va al bajar y vuelve en cuanto se sube.
    if (Math.abs(scrollY - last) < 6) return;
    bar.classList.toggle("se-va", scrollY > last && scrollY > innerHeight * 0.5);
    bar.classList.toggle("con-fondo", scrollY > innerHeight * 0.5);
    last = scrollY;
  }, { passive: true });
}

function menu() {
  const dialog = $<HTMLDialogElement>("#menu");
  if (!dialog) return;
  $("[data-menu]")?.addEventListener("click", () => {
    dialog.showModal();
    lenis?.stop();
    if (!quieto) gsap.from($$("nav a", dialog), { yPercent: 80, opacity: 0, scaleY: 2, transformOrigin: "0 100%", duration: 0.7, ease: "expo.out", stagger: 0.045, delay: 0.12 });
  });
  dialog.addEventListener("close", () => lenis?.start());
  dialog.addEventListener("click", (event) => { if ((event.target as Element).closest("a")) dialog.close(); });
}

const page = document.body.dataset.pagina;
if (page === "panel") {
  void Promise.all([import("./paginas/panel"), import("./paginas/cuenta")]).then(([{ panel }, { formularios }]) => { panel(); formularios(); });
} else {
  const curtain = carga();
  barra();
  menu();
  enlaces();
  cursor();
  sonido();
  // Las letras se miden con la letra definitiva.
  void document.fonts.load("800 1em Anybody").finally(() => {
    golpes();
    cortes();
    imanes();
  });
  if ($("[data-mundo]")) void import("./portada").then(({ portada }) => portada(curtain));
  else void import("./paginas/cuenta").then(({ formularios }) => formularios());
  const relief = $("[data-relieve]");
  if (relief && !quieto) void import("./paginas/ficha").then(({ ficha }) => ficha(relief)).catch(() => undefined);
}
