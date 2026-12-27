/** El formulario de reservas: cada respuesta abre la siguiente pregunta. */
import { dolares, Falla, señala } from "../base/api";
import { $, $$, crea, limita, quieto } from "../base/dom";
import { gsap, ve } from "../base/movimiento";
import { datos, type Cuenta, type Dia, type Pedido } from "./datos";

const semana = ["lu", "ma", "mi", "ju", "vi", "sá", "do"];
const mes = new Intl.DateTimeFormat("es", { month: "long", year: "numeric" });
const largo = new Intl.DateTimeFormat("es", { weekday: "long", day: "numeric", month: "long" });
const dia = (date: string) => new Date(`${date}T12:00`);
const personas = (count: number) => `${count} ${count === 1 ? "persona" : "personas"}`;

/** Los botones de más y menos de toda la página. */
export function contadores(root: ParentNode = document) {
  for (const counter of $$("[data-contador]", root)) {
    const input = $<HTMLInputElement>("input", counter)!;
    const change = (by: number) => {
      input.value = String(limita((Number(input.value) || 0) + by, Number(input.min), Number(input.max)));
      input.dispatchEvent(new Event("change", { bubbles: true }));
      if (!quieto) gsap.fromTo(input, { scaleY: 0.6 }, { scaleY: 1, duration: 0.5, ease: "elastic.out(1.2, 0.4)" });
    };
    $("[data-menos]", counter)!.addEventListener("click", () => change(-1));
    $("[data-mas]", counter)!.addEventListener("click", () => change(1));
  }
}

export function reserva() {
  const form = $<HTMLFormElement>("[data-reserva]");
  if (!form) return;
  contadores(form);
  const field = <T extends HTMLElement = HTMLInputElement>(name: string) => form.elements.namedItem(name) as unknown as T;
  const step = (name: string) => $<HTMLFieldSetElement>(`[data-paso="${name}"]`, form)!;
  const [calendar, hours, summary, lines, total] = [$("[data-calendario]", form)!, $("[data-horas]", form)!, $("[data-resumen]", form)!, $("[data-lineas]", form)!, $("[data-total]", form)!];
  const [pay, send, general] = [$("[data-pago]", form), $<HTMLButtonElement>("[data-enviar]", form)!, $("[data-error-general]", form)!];
  const zones = $$<HTMLInputElement>('[name="zone"]', form);
  const plates = $$("[data-hamburguesa]", form).map((row) => ({ row, slug: row.dataset.hamburguesa!, input: $<HTMLInputElement>("[data-cantidad]", row)! }));
  const chosen = { date: "", time: "", zone: "" };
  let free: Awaited<ReturnType<typeof datos.horas>> = [];
  /** Cada consulta lleva un número: una respuesta vieja no pisa a la nueva. */
  const turns = { calendar: 0, hours: 0, quote: 0 };

  const experience = () => $<HTMLInputElement>('[name="experience"]:checked', form)!;
  const party = () => Number(field("party").value) || 1;
  const order = (): Pedido => ({
    date: chosen.date, party: party(), experience: experience().value, coupon: field("coupon").value.trim(),
    items: plates.map(({ slug, input }) => ({ burger: slug, quantity: Number(input.value) || 0 })).filter(({ quantity }) => quantity > 0),
  });
  const fail = (place: HTMLElement, error: unknown, retry: () => void) => {
    const button = crea("button", { type: "button", className: "enlace", textContent: "Intentar de nuevo" });
    button.addEventListener("click", retry);
    place.replaceChildren(crea("p", { textContent: error instanceof Error ? error.message : "Algo falló." }), button);
  };

  async function loadCalendar() {
    const turn = ++turns.calendar;
    calendar.ariaBusy = "true";
    try {
      const days = await datos.calendario(experience().value, party());
      if (turn !== turns.calendar) return;
      drawCalendar(days);
      if (chosen.date && days.find(({ date }) => date === chosen.date)?.state !== "abierto") pick("");
      else if (chosen.date) void loadHours();
    } catch (error) {
      if (turn === turns.calendar) fail(calendar, error, () => void loadCalendar());
    } finally {
      calendar.ariaBusy = null;
    }
  }

  function drawCalendar(days: Dia[]) {
    const months = new Map<string, Dia[]>();
    for (const item of days) months.set(item.date.slice(0, 7), [...(months.get(item.date.slice(0, 7)) ?? []), item]);
    calendar.replaceChildren(...[...months.values()].map((list) => {
      const grid = crea("div", { className: "mes__dias" }, ...semana.map((name) => crea("span", { textContent: name, ariaHidden: "true" })));
      list.forEach(({ date, state, percent }, index) => {
        const when = dia(date);
        const button = crea("button", { type: "button", className: "dia", textContent: String(when.getDate()), disabled: state !== "abierto" });
        button.dataset.fecha = date;
        button.dataset.estado = state;
        button.setAttribute("aria-pressed", String(date === chosen.date));
        const note = percent ? `, ${Math.abs(percent)} por ciento ${percent < 0 ? "menos" : "más"}` : "";
        button.setAttribute("aria-label", `${largo.format(when)}${state === "abierto" ? note : `, ${state}`}`);
        if (percent && state === "abierto") button.append(crea("small", { textContent: `${percent < 0 ? "−" : "+"}${Math.abs(percent)} %` }));
        if (!index) button.style.gridColumnStart = String(((when.getDay() + 6) % 7) + 1);
        grid.append(button);
      });
      return crea("div", { className: "mes" }, crea("h4", { textContent: mes.format(dia(list[0]!.date)) }), grid);
    }));
    if (!quieto) gsap.from($$(".dia", calendar), { scaleY: 0, transformOrigin: "50% 100%", duration: 0.45, ease: "back.out(2)", stagger: { amount: 0.5 }, clearProps: "transform" });
  }

  function pick(date: string) {
    chosen.date = date;
    for (const button of $$("[data-fecha]", calendar)) button.setAttribute("aria-pressed", String(button.dataset.fecha === date));
    $('[data-error="date"]', form!)!.textContent = "";
    step("time").disabled = !date;
    if (!date) {
      hours.replaceChildren(crea("p", { textContent: "Primero elige un día." }));
      pickTime("");
    } else {
      void loadHours();
      void loadPlates();
    }
    void quote();
  }

  async function loadHours() {
    const turn = ++turns.hours;
    try {
      const list = await datos.horas(chosen.date, experience().value, party());
      if (turn !== turns.hours) return;
      free = list;
      if (!list.length) hours.replaceChildren(crea("p", { textContent: "Ese día ya no queda lugar. Prueba con otro." }));
      else hours.replaceChildren(...list.map(({ time }) => {
        const input = document.createElement("input");
        Object.assign(input, { type: "radio", name: "time", value: time, checked: time === chosen.time });
        return crea("label", { className: "opcion opcion--hora" }, input, time);
      }));
      if (!quieto && !chosen.time) gsap.from([...hours.children], { y: 24, opacity: 0, duration: 0.4, stagger: 0.02, ease: "power3.out" });
      pickTime(list.some(({ time }) => time === chosen.time) ? chosen.time : "");
    } catch (error) {
      if (turn === turns.hours) fail(hours, error, () => void loadHours());
    }
  }

  function pickTime(time: string) {
    chosen.time = time;
    step("zone").disabled = !time;
    const slot = free.find((item) => item.time === time);
    for (const input of zones) {
      const left = slot?.zones.find(({ slug }) => slug === input.value)?.left ?? 0;
      const here = !time || (slot?.zones.some(({ slug }) => slug === input.value) ?? false);
      input.disabled = Boolean(time) && !left;
      input.closest("label")!.hidden = !experience().dataset.zonas!.split(" ").includes(input.value);
      const label = $("[data-libres]", input.closest("label")!)!;
      label.textContent = !time ? "" : !here || !left ? "Sin lugar a esta hora" : left <= 6 ? `Solo ${left} lugares` : `${left} lugares libres`;
      if (input.checked && (input.disabled || input.closest("label")!.hidden)) input.checked = false;
    }
    const open = zones.filter((input) => !input.disabled && !input.closest("label")!.hidden);
    // Si solo hay una opción, no hace falta preguntar.
    if (time && open.length === 1) open[0]!.checked = true;
    chosen.zone = zones.find((input) => input.checked)?.value ?? "";
    write();
  }

  async function loadPlates() {
    const date = chosen.date;
    const list = await datos.carta(date).catch(() => []);
    if (date !== chosen.date) return;
    for (const { row, slug, input } of plates) {
      const today = list.find((item) => item.slug === slug);
      if (!today) continue;
      $("[data-precio]", row)!.textContent = dolares(today.price_cents);
      $("[data-quedan]", row)!.textContent = today.left ? `quedan ${today.left}` : "agotada ese día";
      input.max = String(Math.min(16, today.left));
      if (Number(input.value) > today.left) input.value = String(today.left);
    }
  }

  let quoted: Cuenta | null = null;
  let waiting = 0;
  function quote() {
    clearTimeout(waiting);
    if (!chosen.date) {
      quoted = null;
      write();
      return;
    }
    waiting = window.setTimeout(async () => {
      const turn = ++turns.quote;
      const place = $('[data-error="coupon"]', form!)!;
      const asked = order();
      try {
        const answer = await datos.cotiza(asked);
        if (turn !== turns.quote) return;
        quoted = answer;
        place.textContent = "";
      } catch (error) {
        if (turn !== turns.quote || !(error instanceof Falla)) return;
        const about = error.campos.find((item) => item.field === "coupon");
        place.textContent = about?.message ?? "";
        // El cupón no sirvió: el total sigue, sin él.
        if (about) quoted = await datos.cotiza({ ...asked, coupon: "" }).catch(() => quoted);
      }
      write();
    }, 220);
  }

  /** Pone la comanda al día. */
  function write() {
    const name = $("strong", experience().closest("label")!)!.textContent!;
    const zone = zones.find((input) => input.value === chosen.zone);
    const rows: [string, string][] = [["Experiencia", name], ["Personas", personas(party())]];
    if (chosen.date) rows.push(["Día", largo.format(dia(chosen.date))]);
    if (chosen.time) rows.push(["Hora", chosen.time]);
    if (zone) rows.push(["Lugar", $("strong", zone.closest("label")!)!.textContent!]);
    summary.replaceChildren(...rows.map(([term, value]) => crea("div", {}, crea("dt", { textContent: term }), crea("dd", { textContent: value }))));
    const list = quoted?.lines.map(({ name, quantity, unit_cents }) => [`${quantity} × ${name}`, dolares(quantity * unit_cents)]) ?? [];
    if (quoted?.discount_cents) list.push([`Cupón ${field("coupon").value.trim().toUpperCase()}`, dolares(-quoted.discount_cents)]);
    if (quoted?.season && list.length) list.push([`Con precios de ${quoted.season}`, ""]);
    lines.replaceChildren(...list.map(([label, value]) => crea("li", {}, crea("span", { textContent: label! }), crea("span", { textContent: value! }))));
    const text = dolares(quoted?.total_cents ?? 0);
    if (total.textContent !== text) {
      total.textContent = text;
      if (!quieto) gsap.fromTo(total, { scaleY: 0.4, transformOrigin: "50% 100%" }, { scaleY: 1, duration: 0.6, ease: "elastic.out(1.2, 0.45)" });
    }
    if (pay) pay.hidden = !quoted?.total_cents;
  }

  function changeExperience() {
    const [min, max] = [Number(experience().dataset.min), Math.min(8, Number(experience().dataset.max))];
    const input = field("party");
    [input.min, input.max] = [String(min), String(max)];
    input.value = String(limita(party(), min, max));
    void loadCalendar();
    pickTime(chosen.time);
    void quote();
  }

  calendar.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("[data-fecha]");
    if (button) pick(button.dataset.fecha!);
  });
  // Lo que se corrige deja de estar marcado, también cuando lo llena el navegador.
  const corrected = (event: Event) => {
    const input = event.target as HTMLInputElement;
    if (!input.name || input.name === "coupon") return;
    input.removeAttribute("aria-invalid");
    const place = $(`[data-error="${CSS.escape(input.name)}"]`, form);
    if (place) place.textContent = "";
    general.textContent = "";
  };
  form.addEventListener("input", corrected);
  form.addEventListener("change", corrected);
  form.addEventListener("change", (event) => {
    const input = event.target as HTMLInputElement;
    if (input.name === "experience") changeExperience();
    else if (input.name === "party") {
      input.value = String(limita(Math.round(party()), Number(input.min), Number(input.max)));
      void loadCalendar();
      void quote();
    } else if (input.name === "time") {
      $('[data-error="time"]', form)!.textContent = "";
      pickTime(input.value);
    } else if (input.name === "zone") {
      $('[data-error="zone"]', form)!.textContent = "";
      chosen.zone = input.value;
      write();
    } else if (input.name === "coupon" || input.matches("[data-cantidad]")) {
      if (input.matches("[data-cantidad]")) input.setAttribute("value", input.value);
      void quote();
    }
  });
  // Enter en un campo no envía a medias: solo el botón reserva.
  form.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.target as Element).matches("input:not([type=checkbox], [type=radio])")) event.preventDefault();
  });

  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    general.textContent = "";
    const value = (name: string) => field(name).value.trim();
    const missing = [
      !chosen.date && { field: "date", message: "Elige un día." },
      chosen.date && !chosen.time && { field: "time", message: "Elige una hora." },
      chosen.time && !chosen.zone && { field: "zone", message: "Elige en qué parte de la casa." },
      !value("name") && { field: "name", message: "Escribe tu nombre." },
      !field("email").checkValidity() && { field: "email", message: "Escribe un correo válido." },
      !value("phone") && { field: "phone", message: "Escribe un teléfono." },
      !field("accept").checked && { field: "accept", message: "Falta aceptar que guardemos tus datos." },
    ].filter((item) => typeof item === "object");
    if (missing.length) {
      señala(form, missing);
      general.textContent = missing.length === 1 ? missing[0]!.message : `Faltan ${missing.length} datos. Están marcados en el formulario.`;
      return;
    }
    send.disabled = true;
    send.textContent = "Reservando";
    try {
      const { url, checkout } = await datos.reserva({
        ...order(), time: chosen.time, zone: chosen.zone, name: value("name"), email: value("email"), phone: value("phone"), notes: value("notes"),
        payment: $<HTMLInputElement>('[name="payment"]:checked', form)?.value ?? "en_casa", accept: true, website: value("website"),
      });
      send.textContent = "Mesa lista";
      const stage = $(".armado");
      if (stage && !quieto) ve(stage, stage.offsetHeight - innerHeight);
      // Un momento para celebrar antes de cambiar de página.
      setTimeout(() => document.dispatchEvent(new Event("reservada")), 1000);
      setTimeout(() => location.assign(checkout ?? url), quieto ? 0 : 2900);
    } catch (error) {
      send.disabled = false;
      send.textContent = "Reservar mesa";
      const loose = error instanceof Falla ? señala(form, error.campos) : [];
      general.textContent = loose[0] ?? (error instanceof Error ? error.message : "Algo falló. Intenta de nuevo.");
      // Alguien pudo ganar el lugar mientras se llenaba el formulario.
      if (error instanceof Falla && error.estado === 409) void loadCalendar();
    }
  });

  // Atajos desde otras secciones.
  const add = (slug: string) => {
    const plate = plates.find((item) => item.slug === slug);
    if (!plate) return;
    plate.input.value = String(Math.min(Number(plate.input.max), Math.max(1, Number(plate.input.value) + 1)));
    plate.input.dispatchEvent(new Event("change", { bubbles: true }));
  };
  document.addEventListener("click", (event) => {
    const target = event.target as Element;
    const slug = target.closest<HTMLElement>("[data-apartar]")?.dataset.apartar;
    if (slug) add(slug);
    const wanted = target.closest<HTMLElement>("[data-elegir-experiencia]")?.dataset.elegirExperiencia;
    const option = wanted && $<HTMLInputElement>(`[name="experience"][value="${CSS.escape(wanted)}"]`, form);
    if (option && !option.checked) {
      option.checked = true;
      changeExperience();
    }
  });
  const asked = new URLSearchParams(location.search).get("apartar");
  if (asked) add(asked);

  let soon = 0;
  datos.avisa((date) => {
    clearTimeout(soon);
    soon = window.setTimeout(() => {
      void loadCalendar();
      if (date === "todo" || date === chosen.date) void loadPlates();
    }, 400 + Math.random() * 900);
  });
  changeExperience();
}
