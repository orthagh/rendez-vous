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
