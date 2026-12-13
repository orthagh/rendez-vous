// Icône de la fenêtre avec le jour du mois, comme l'agenda de macOS :
// la page de l'icône de l'appli, avec la date en gros. Mise à jour à minuit.

import { isTauri } from "@tauri-apps/api/core";
import { Image } from "@tauri-apps/api/image";
import { getCurrentWindow } from "@tauri-apps/api/window";

const FONT = '"Inter Variable", Inter, "Segoe UI", sans-serif';

/** Couleur d'accent courante (bleu par défaut), en #rrggbb. */
function accentColor(): string {
  const value = getComputedStyle(document.documentElement).getPropertyValue("--accent-bg").trim();
  return /^#[0-9a-f]{6}$/i.test(value) ? value : "#3584e4";
}

/** Mélange une couleur #rrggbb avec du blanc (`amount` entre 0 et 1). */
function lighten(hex: string, amount: number): string {
  const channel = (i: number) => {
    const c = Number.parseInt(hex.slice(i, i + 2), 16);
    return Math.round(c + (255 - c) * amount)
      .toString(16)
      .padStart(2, "0");
  };
  return `#${channel(1)}${channel(3)}${channel(5)}`;
}

/** Dessine l'icône (géométrie de src-tauri/icons/app-icon.svg, 128 unités),
 * bandeau à la couleur d'accent. */
export function drawDayIcon(day: number, size = 64, accent = accentColor()): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");
  if (!ctx) return canvas;
  ctx.scale(size / 128, size / 128);
  const rect = (x: number, y: number, w: number, h: number, r: number, fill: string | CanvasGradient) => {
    ctx.beginPath();
    ctx.roundRect(x, y, w, h, r);
    ctx.fillStyle = fill;
    ctx.fill();
  };
  // Tranche, page, bandeau bleu.
  rect(12, 20, 104, 96, 16, "#c0bfbc");
  rect(12, 14, 104, 96, 16, "#ffffff");
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(12, 14, 104, 96, 16);
  ctx.clip();
  const band = ctx.createLinearGradient(0, 14, 0, 44);
  band.addColorStop(0, lighten(accent, 0.25));
  band.addColorStop(1, accent);
  ctx.fillStyle = band;
  ctx.fillRect(12, 14, 104, 30);
  ctx.restore();
  // Anneaux.
  for (const x of [34, 84]) {
    rect(x, 6, 10, 22, 5, "#deddda");
    rect(x, 18, 10, 10, 5, "#9a9996");
  }
  // Le jour, en gros, centré sous le bandeau.
  ctx.fillStyle = "#241f31";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.font = `700 ${day < 10 ? 62 : 58}px ${FONT}`;
  ctx.fillText(String(day), 64, 80, 96);
  return canvas;
}

/** Applique l'icône du jour : fenêtre dans l'appli, favicon dans le navigateur. */
export async function applyDayIcon(date = new Date()): Promise<void> {
  await document.fonts.load(`700 58px ${FONT}`).catch(() => []);
  const day = date.getDate();
  if (isTauri()) {
    const canvas = drawDayIcon(day, 64);
    const data = canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height);
    if (!data) return;
    const image = await Image.new(data.data.buffer as ArrayBuffer, canvas.width, canvas.height);
    await getCurrentWindow().setIcon(image);
  } else {
    let link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
    if (!link) {
      link = document.createElement("link");
      link.rel = "icon";
      document.head.append(link);
    }
    link.type = "image/png";
    link.href = drawDayIcon(day, 64).toDataURL("image/png");
  }
}

/** Tient l'icône à jour (minuit, retour de veille) ; renvoie l'arrêt. */
export function keepDayIcon(): () => void {
  let shown = -1;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const refresh = () => {
    const now = new Date();
    if (now.getDate() !== shown) {
      shown = now.getDate();
      applyDayIcon(now).catch((e) => console.warn("icône du jour :", e));
    }
    const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1, 0, 0, 5);
    clearTimeout(timer);
    timer = setTimeout(refresh, midnight.getTime() - now.getTime());
  };
  // Changement de couleur d'accent : redessiner tout de suite.
  const redraw = () => {
    shown = -1;
    refresh();
  };
  refresh();
  window.addEventListener("focus", refresh);
  window.addEventListener("accent-change", redraw);
  return () => {
    clearTimeout(timer);
    window.removeEventListener("focus", refresh);
    window.removeEventListener("accent-change", redraw);
  };
}
