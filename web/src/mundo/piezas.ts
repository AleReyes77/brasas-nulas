/** Medidas de cada capa. Aparte de la escena, porque la carga las necesita antes que three.js. */
export interface Forma { grosor: number; curva: number; blando?: number; brasa?: number }

export const NOMBRES = ["pan", "pepinillo", "cebolla", "tocino", "queso", "carne", "tomate", "lechuga", "base"] as const;
export type Capa = (typeof NOMBRES)[number];

/** Ancho y altura en la hamburguesa armada, medidos sobre la foto original (480 px = 1). */
export const PIEZAS: Record<Capa, { ancho: number; alto: number; y: number; forma: Forma }> = {
  pan: { ancho: 0.95, alto: 389 / 869, y: 0.505, forma: { grosor: 0.05, curva: 0.3, brasa: 0.35 } },
  pepinillo: { ancho: 1, alto: 128 / 1078, y: 0.3, forma: { grosor: 0.03, curva: 0.26 } },
  cebolla: { ancho: 1.02, alto: 191 / 1152, y: 0.245, forma: { grosor: 0.03, curva: 0.28 } },
  tocino: { ancho: 0.99, alto: 342 / 1044, y: 0.165, forma: { grosor: 0.12, curva: 0.24, blando: 0.012 } },
  queso: { ancho: 1.04, alto: 538 / 1159, y: 0.02, forma: { grosor: 0.12, curva: 0.26, blando: 0.006 } },
  carne: { ancho: 0.92, alto: 311 / 943, y: 0.01, forma: { grosor: 0.05, curva: 0.32, brasa: 0.9 } },
  tomate: { ancho: 1, alto: 353 / 1076, y: -0.135, forma: { grosor: 0.1, curva: 0.26 } },
  lechuga: { ancho: 1.03, alto: 576 / 1114, y: -0.255, forma: { grosor: 0.18, curva: 0.24, blando: 0.014, brasa: 0.12 } },
  base: { ancho: 0.92, alto: 297 / 972, y: -0.42, forma: { grosor: 0.05, curva: 0.3, brasa: 0.6 } },
};
/** De atrás hacia delante: el queso cae sobre la carne y la carne sobre el tomate. */
export const ORDEN: Capa[] = ["base", "lechuga", "tomate", "carne", "queso", "tocino", "cebolla", "pepinillo", "pan"];
