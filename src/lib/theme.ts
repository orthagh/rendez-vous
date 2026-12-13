// Thème de l'interface : celui du système, ou clair / sombre imposé.

export type Theme = "system" | "light" | "dark";

const KEY = "rendez-vous.theme";

export function savedTheme(): Theme {
  const t = localStorage.getItem(KEY);
  return t === "light" || t === "dark" ? t : "system";
}

/** Applique le thème (attribut data-theme lu par app.css) et le mémorise. */
export function applyTheme(theme: Theme): void {
  if (theme === "system") {
    delete document.documentElement.dataset.theme;
    localStorage.removeItem(KEY);
  } else {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem(KEY, theme);
  }
}

/** Couleurs d'accent de GNOME ; « blue » est celle par défaut. */
export const ACCENTS = [
  { value: "blue", label: "Bleu", color: "#3584e4" },
  { value: "teal", label: "Sarcelle", color: "#2190a4" },
  { value: "green", label: "Vert", color: "#3a944a" },
  { value: "yellow", label: "Jaune", color: "#c88800" },
  { value: "orange", label: "Orange", color: "#ed5b00" },
  { value: "red", label: "Rouge", color: "#e62d42" },
  { value: "pink", label: "Rose", color: "#d56199" },
  { value: "purple", label: "Violet", color: "#9141ac" },
  { value: "slate", label: "Ardoise", color: "#6f8396" },
] as const;

export type Accent = (typeof ACCENTS)[number]["value"];

const ACCENT_KEY = "rendez-vous.accent";

export function savedAccent(): Accent {
  const a = localStorage.getItem(ACCENT_KEY);
  return ACCENTS.find((x) => x.value === a)?.value ?? "blue";
}

/** Applique la couleur d'accent (attribut data-accent lu par app.css). */
export function applyAccent(accent: Accent): void {
  if (accent === "blue") {
    delete document.documentElement.dataset.accent;
    localStorage.removeItem(ACCENT_KEY);
  } else {
    document.documentElement.dataset.accent = accent;
    localStorage.setItem(ACCENT_KEY, accent);
  }
  window.dispatchEvent(new Event("accent-change"));
}
