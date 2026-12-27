/** El final: las nueve capas caen una sobre otra. */
import { $, quieto } from "../base/dom";
import { ScrollTrigger } from "../base/movimiento";
import { suena } from "../base/sonido";
import type { Mundo } from "../mundo/mundo";

export function reservas(mundo: Mundo | null) {
  const stage = $(".armado");
  const form = $("[data-reserva]");
  if (!stage || !form || !mundo || quieto) return;
  mundo.capas.alCaer = (layer) => {
    mundo.sacude(layer === "pan" ? 1.6 : 0.8);
    suena("hierro", layer === "pan" ? 0.55 : 0.22);
  };
  const { armado } = mundo;
  ScrollTrigger.create({ trigger: stage, start: "top 55%", end: "bottom bottom", onUpdate: ({ progress }) => { armado.t = progress; }, onRefresh: ({ progress }) => { armado.t = progress; } });
  ScrollTrigger.create({ trigger: form, start: "top bottom", end: "top 8%", onUpdate: ({ progress }) => { armado.salida = progress; }, onRefresh: ({ progress }) => { armado.salida = progress; } });
  document.addEventListener("reservada", () => mundo.capas.celebra());
}
