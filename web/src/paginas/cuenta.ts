/** Formularios sencillos: mandan JSON y muestran lo que responde el servidor. */
import { Falla, pide, señala } from "../base/api";
import { $, $$, vista } from "../base/dom";

export function formularios() {
  for (const form of $$<HTMLFormElement>("[data-formulario]")) {
    const message = $("[data-mensaje]", form)!;
    const button = $<HTMLButtonElement>("button", form)!;
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (vista) { message.textContent = "Esta copia no tiene servidor. Abre el proyecto con F5."; return; }
      const values: Record<string, unknown> = Object.fromEntries(new FormData(form));
      for (const box of $$<HTMLInputElement>('[type="checkbox"]', form)) values[box.name] = box.checked;
      button.disabled = true;
      message.textContent = "";
      try {
        const answer = await pide<{ url?: string; message?: string }>(form.dataset.formulario!, values);
        señala(form, []);
        if (answer.url) return location.assign(answer.url);
        message.textContent = answer.message ?? "Listo.";
        for (const secret of $$<HTMLInputElement>('[type="password"]', form)) secret.value = "";
      } catch (error) {
        const loose = error instanceof Falla ? señala(form, error.campos) : [];
        message.textContent = loose[0] ?? (error instanceof Falla && error.campos.length ? "" : (error as Error).message);
      }
      button.disabled = false;
    });
  }
  $("[data-salir]")?.addEventListener("click", async () => {
    await pide("/api/cuenta/salir", {}).catch(() => undefined);
    location.assign("/");
  });
  // El banco avisa por su lado: se pregunta cada tanto si ya llegó, durante dos minutos.
  if ($("[data-esperar-pago]")) {
    const tries = Number(sessionStorage.getItem("pago") ?? 0);
    if (tries < 24) setTimeout(() => { sessionStorage.setItem("pago", String(tries + 1)); location.reload(); }, 5000);
  } else sessionStorage.removeItem("pago");
}
