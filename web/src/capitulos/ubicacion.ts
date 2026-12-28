import { $, alAcercarse, quieto, tactil } from "../base/dom";
import { ScrollTrigger } from "../base/movimiento";

/** El mapa se carga solo cuando hace falta y baja volando hasta la puerta. */
export function ubicacion() {
  const box = $("[data-mapa]");
  if (!box) return;
  alAcercarse(box, async () => {
    const { map: create, tileLayer, marker, icon } = (await import("leaflet")).default;
    const house: [number, number] = [Number(box.dataset.lat), Number(box.dataset.lng)];
    const map = create(box, { scrollWheelZoom: false, dragging: !tactil, zoomSnap: 0.25 }).setView(house, quieto ? 15 : 12);
    map.attributionControl.setPrefix(false);
    tileLayer("https://tile.openstreetmap.org/{z}/{x}/{y}.png", { maxZoom: 18, attribution: '© <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>' }).addTo(map);
    const bun = icon({ iconUrl: "/static/capas/pan-chica.webp", iconSize: [112, 50], className: "mapa__pan" });
    marker(house, { icon: bun, alt: "Brasas Nulas", title: "Brasas Nulas", keyboard: false }).addTo(map);
    // En el teléfono, el mapa no atrapa el dedo hasta que se toca.
    if (tactil) box.addEventListener("click", () => map.dragging.enable(), { once: true });
    if (quieto) return;
    ScrollTrigger.create({
      trigger: box, start: "top 72%", once: true,
      onEnter: () => {
        box.classList.add("abierto");
        map.flyTo(house, 15.5, { duration: 3.4 });
      },
    });
  });
}
