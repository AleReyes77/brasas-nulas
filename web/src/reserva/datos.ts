/** De dónde salen los cupos: del servidor o, en la copia para Go Live, de un archivo. */
import { pide } from "../base/api";
import { vista } from "../base/dom";

export interface Dia { date: string; state: "abierto" | "completo" | "cerrado"; percent: number }
export interface Hora { time: string; zones: { slug: string; left: number }[] }
export interface Oferta { slug: string; name: string; price_cents: number; left: number }
export interface Cuenta { lines: { name: string; quantity: number; unit_cents: number }[]; season: string; subtotal_cents: number; discount_cents: number; total_cents: number }
export interface Pedido { date: string; party: number; experience: string; items: { burger: string; quantity: number }[]; coupon: string }
export interface Reserva extends Pedido { time: string; zone: string; name: string; email: string; phone: string; notes: string; payment: string; accept: boolean; website: string }

interface Fuente {
  calendario(experience: string, party: number): Promise<Dia[]>;
  horas(date: string, experience: string, party: number): Promise<Hora[]>;
  carta(date: string): Promise<Oferta[]>;
  cotiza(order: Pedido): Promise<Cuenta>;
  reserva(order: Reserva): Promise<{ code: string; url: string; checkout: string | null }>;
  /** Avisa cuando cambia el cupo de un día, o de todos. */
  avisa(changed: (date: string) => void): void;
}

const query = (values: Record<string, string | number>) => new URLSearchParams(Object.entries(values).map(([key, value]) => [key, String(value)]));

const servidor: Fuente = {
  calendario: (experience, party) => pide(`/api/calendario?${query({ experience, party })}`),
  horas: (date, experience, party) => pide(`/api/horas?${query({ date, experience, party })}`),
  carta: (date) => pide(`/api/carta?${query({ date })}`),
  cotiza: (order) => pide("/api/cotizar", order),
  reserva: (order) => pide("/api/reservas", order),
  avisa(changed) {
    // Solo con la página a la vista: cada conexión abierta le cuesta al servidor.
    let source: EventSource | null = null;
    const listen = () => {
      if (document.hidden) { source?.close(); source = null; return; }
      if (source) return;
      source = new EventSource("/api/en-vivo");
      source.addEventListener("cupo", (event) => changed((event as MessageEvent<string>).data));
    };
    document.addEventListener("visibilitychange", listen);
    listen();
  },
};

interface Copia { horas: Record<string, Hora[][]>; carta: Oferta[]; precios: Record<string, { name: string; price_cents: number }> }
let copia: Promise<Copia> | null = null;
const lee = () => (copia ??= fetch("/horario.json").then((response) => response.json() as Promise<Copia>));

const archivo: Fuente = {
  async calendario(experience) {
    const week = (await lee()).horas[experience] ?? [];
    const today = new Date();
    return Array.from({ length: 60 }, (_, index) => {
      const day = new Date(today.getFullYear(), today.getMonth(), today.getDate() + index);
      const date = [day.getFullYear(), String(day.getMonth() + 1).padStart(2, "0"), String(day.getDate()).padStart(2, "0")].join("-");
      return { date, state: index && week[day.getDay()]?.length ? "abierto" : "cerrado", percent: 0 } satisfies Dia;
    });
  },
  horas: async (date, experience) => (await lee()).horas[experience]?.[new Date(`${date}T12:00`).getDay()] ?? [],
  carta: async () => (await lee()).carta,
  async cotiza({ experience, party, items }) {
    const { carta, precios } = await lee();
    const lines = items.flatMap(({ burger, quantity }) => {
      const plate = carta.find(({ slug }) => slug === burger);
      return plate ? [{ name: plate.name, quantity, unit_cents: plate.price_cents }] : [];
    });
    const price = precios[experience];
    if (price?.price_cents) lines.unshift({ name: price.name, quantity: party, unit_cents: price.price_cents });
    const total = lines.reduce((sum, line) => sum + line.quantity * line.unit_cents, 0);
    return { lines, season: "", subtotal_cents: total, discount_cents: 0, total_cents: total };
  },
  reserva: () => Promise.reject(new Error("Esta copia no tiene servidor. Para reservar de verdad, abre el proyecto en VS Code y pulsa F5.")),
  avisa: () => undefined,
};

export const datos = vista ? archivo : servidor;
