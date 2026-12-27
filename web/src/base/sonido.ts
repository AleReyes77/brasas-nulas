/** Sonidos reales de cocina. Nada suena hasta que alguien lo pide. */
import { $ } from "./dom";
import { gsap, velocidad } from "./movimiento";

type Efecto = "llama" | "hierro";

let context: AudioContext | null = null;
let master: GainNode | null = null;
let sizzle: BiquadFilterNode | null = null;
const effects = new Map<Efecto, AudioBuffer>();

async function load(name: string) {
  const data = await (await fetch(`/static/audio/${name}.mp3`)).arrayBuffer();
  return context!.decodeAudioData(data);
}

async function start() {
  context = new AudioContext();
  master = new GainNode(context, { gain: 0 });
  master.connect(context.destination);
  sizzle = new BiquadFilterNode(context, { type: "lowpass", frequency: 1800 });
  sizzle.connect(master);
  const [loop, llama, hierro] = await Promise.all([load("brasa"), load("llama"), load("hierro")]);
  effects.set("llama", llama).set("hierro", hierro);
  const source = new AudioBufferSourceNode(context, { buffer: loop, loop: true });
  source.connect(sizzle);
  source.start();
  // Al recorrer rápido, la brasa se aviva.
  gsap.ticker.add(() => {
    sizzle?.frequency.setTargetAtTime(1500 + Math.abs(velocidad()) * 9000, context!.currentTime, 0.12);
  });
}

export function suena(name: Efecto, volume = 0.5) {
  const buffer = effects.get(name);
  if (!context || !master || !buffer || context.state !== "running") return;
  const gain = new GainNode(context, { gain: volume });
  const source = new AudioBufferSourceNode(context, { buffer, playbackRate: 0.92 + Math.random() * 0.16 });
  source.connect(gain).connect(master);
  source.start();
}

export function sonido() {
  const button = $<HTMLButtonElement>("[data-sonido]");
  if (!button || typeof AudioContext === "undefined") return;
  const text = $(".sonido__texto", button);
  button.hidden = false;
  button.addEventListener("click", async () => {
    const on = button.getAttribute("aria-pressed") !== "true";
    button.setAttribute("aria-pressed", String(on));
    button.setAttribute("aria-label", on ? "Apagar el sonido" : "Oír la brasa");
    if (text) text.textContent = on ? "Apagar sonido" : "Oír la brasa";
    if (!context) await start();
    await context?.resume();
    master?.gain.setTargetAtTime(on ? 0.8 : 0, context!.currentTime, 0.4);
    if (!on) setTimeout(() => button.getAttribute("aria-pressed") === "false" && context?.suspend(), 1600);
  });
  document.addEventListener("visibilitychange", () => {
    if (button.getAttribute("aria-pressed") === "true") void (document.hidden ? context?.suspend() : context?.resume());
  });
}
