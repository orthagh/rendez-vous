// Météo des jours à venir, d'après Open-Meteo (gratuit, sans clé).
// Seules les coordonnées de la ville choisie quittent la machine ; sans
// ville choisie, aucune requête n'est faite.

import { addDays, type DayKey, dayKey } from "./dates";
import { _, lang, pgettext } from "./i18n";

export interface WeatherPlace {
  name: string;
  latitude: number;
  longitude: number;
  /** Département, région, pays (« Gers, Occitanie, France »). */
  detail?: string;
}

export type WeatherKind = "sun" | "partly" | "cloud" | "fog" | "rain" | "snow" | "storm";

export interface DayWeather {
  /** Jour concerné. */
  day: DayKey;
  kind: WeatherKind;
  /** Libellé dans la langue de l'interface (« Averses »…). */
  label: string;
  max: number;
  min: number;
  /** Détail affiché au clic, quand Open-Meteo le fournit. */
  rainChance?: number;
  /** Cumul de précipitations, en mm. */
  rain?: number;
  /** Vent maximal, en km/h. */
  wind?: number;
  /** Lever et coucher du soleil, heure locale du lieu (« 08:32 »). */
  sunrise?: string;
  sunset?: string;
}

/** Codes météo de l'OMS (champ `weather_code` d'Open-Meteo). */
export function describeWeather(code: number): { kind: WeatherKind; label: string } {
  if (code === 0) return { kind: "sun", label: _("Ensoleillé") };
  if (code === 1) return { kind: "sun", label: _("Plutôt ensoleillé") };
  if (code === 2) return { kind: "partly", label: _("Éclaircies") };
  if (code === 3) return { kind: "cloud", label: pgettext("météo", "Couvert") };
  if (code === 45 || code === 48) return { kind: "fog", label: _("Brouillard") };
  if (code >= 51 && code <= 57) return { kind: "rain", label: _("Bruine") };
  if (code >= 61 && code <= 67) return { kind: "rain", label: _("Pluie") };
  if (code >= 71 && code <= 77) return { kind: "snow", label: _("Neige") };
  if (code >= 80 && code <= 82) return { kind: "rain", label: _("Averses") };
  if (code === 85 || code === 86) return { kind: "snow", label: _("Averses de neige") };
  if (code >= 95) return { kind: "storm", label: _("Orages") };
  return { kind: "cloud", label: _("Nuageux") };
}

/** Infobulle d'un jour : « Éclaircies, 12° / 4° ». */
export function weatherTitle(w: DayWeather): string {
  return _("{label}, {max}° / {min}°", { label: w.label, max: w.max, min: w.min });
}

interface ForecastResponse {
  daily?: {
    time: string[];
    weather_code: number[];
    temperature_2m_max: number[];
    temperature_2m_min: number[];
    precipitation_probability_max?: (number | null)[];
    precipitation_sum?: (number | null)[];
    wind_speed_10m_max?: (number | null)[];
    sunrise?: string[];
    sunset?: string[];
  };
}

/** Convertit la réponse d'Open-Meteo en météo par jour. */
export function parseForecast(data: ForecastResponse): Map<DayKey, DayWeather> {
  const out = new Map<DayKey, DayWeather>();
  const daily = data.daily;
  if (!daily) return out;
  daily.time.forEach((key, i) => {
    const code = daily.weather_code[i];
    const max = daily.temperature_2m_max[i];
    const min = daily.temperature_2m_min[i];
    if (code === undefined || max === undefined || min === undefined) return;
    const w: DayWeather = {
      day: key,
      ...describeWeather(code),
      max: Math.round(max) || 0,
      min: Math.round(min) || 0,
    };
    const chance = daily.precipitation_probability_max?.[i];
    if (typeof chance === "number") w.rainChance = Math.round(chance);
    const rain = daily.precipitation_sum?.[i];
    if (typeof rain === "number") w.rain = Math.round(rain * 10) / 10;
    const wind = daily.wind_speed_10m_max?.[i];
    if (typeof wind === "number") w.wind = Math.round(wind);
    const sunrise = daily.sunrise?.[i]?.slice(11, 16);
    if (sunrise) w.sunrise = sunrise;
    const sunset = daily.sunset?.[i]?.slice(11, 16);
    if (sunset) w.sunset = sunset;
    out.set(key, w);
  });
  return out;
}

const PLACE_KEY = "rendez-vous.weather-place";
/** « .v2 » : le cache précédent n'avait pas le détail (pluie, vent, soleil). */
const CACHE_KEY = "rendez-vous.weather-cache.v2";
localStorage.removeItem("rendez-vous.weather-cache");
/** Les prévisions sont relues au plus toutes les 3 heures. */
const MAX_AGE = 3 * 3600 * 1000;

export function savedPlace(): WeatherPlace | null {
  try {
    return JSON.parse(localStorage.getItem(PLACE_KEY) ?? "null") as WeatherPlace | null;
  } catch {
    return null;
  }
}

export function savePlace(place: WeatherPlace | null): void {
  if (place) localStorage.setItem(PLACE_KEY, JSON.stringify(place));
  else localStorage.removeItem(PLACE_KEY);
  localStorage.removeItem(CACHE_KEY);
}

/** Ville proposée pendant la saisie, avec de quoi la distinguer de ses homonymes. */
export interface PlaceSuggestion extends WeatherPlace {
  detail: string;
}

interface GeocodingResult {
  name: string;
  latitude: number;
  longitude: number;
  admin1?: string;
  admin2?: string;
  country?: string;
}

/** Libellé secondaire d'une ville : département, région, pays, sans doublon. */
export function placeDetail(r: Omit<GeocodingResult, "latitude" | "longitude">): string {
  const parts = [r.admin2, r.admin1, r.country].filter((p): p is string => !!p && p !== r.name);
  return [...new Set(parts)].join(", ");
}

/** Villes et villages dont le nom commence par `query` (2 lettres au moins). */
export async function searchPlaces(query: string, count = 8): Promise<PlaceSuggestion[]> {
  const name = query.trim();
  if (name.length < 2) return [];
  const url = new URL("https://geocoding-api.open-meteo.com/v1/search");
  url.search = new URLSearchParams({
    name,
    count: String(count),
    language: lang === "pt_BR" ? "pt" : lang,
    format: "json",
  }).toString();
  const res = await fetch(url);
  if (!res.ok) throw new Error(_("Recherche de ville impossible ({status})", { status: res.status }));
  const data = (await res.json()) as { results?: GeocodingResult[] };
  return (data.results ?? []).map((r) => ({
    name: r.name,
    latitude: r.latitude,
    longitude: r.longitude,
    detail: placeDetail(r),
  }));
}

/** Quelques villes pour le mode démo (pas de réseau). */
const DEMO_PLACES: PlaceSuggestion[] = [
  { name: "Paris", detail: "Paris, Île-de-France, France", latitude: 48.85, longitude: 2.35 },
  { name: "Lyon", detail: "Rhône, Auvergne-Rhône-Alpes, France", latitude: 45.75, longitude: 4.85 },
  { name: "Lille", detail: "Nord, Hauts-de-France, France", latitude: 50.63, longitude: 3.06 },
  { name: "Saint-Malo", detail: "Ille-et-Vilaine, Bretagne, France", latitude: 48.65, longitude: -2.01 },
  { name: "Saint-Martin", detail: "Gers, Occitanie, France", latitude: 43.66, longitude: 0.36 },
];

export function demoPlaces(query: string): PlaceSuggestion[] {
  const q = query.trim().toLowerCase();
  return q.length < 2 ? [] : DEMO_PLACES.filter((p) => p.name.toLowerCase().startsWith(q));
}

/** Prévisions sur 16 jours, depuis le cache s'il est récent. */
export async function forecast(place: WeatherPlace): Promise<Map<DayKey, DayWeather>> {
  const cached = readCache(place);
  if (cached) return parseForecast(cached);
  const url = new URL("https://api.open-meteo.com/v1/forecast");
  url.search = new URLSearchParams({
    latitude: place.latitude.toFixed(2),
    longitude: place.longitude.toFixed(2),
    daily: [
      "weather_code",
      "temperature_2m_max",
      "temperature_2m_min",
      "precipitation_probability_max",
      "precipitation_sum",
      "wind_speed_10m_max",
      "sunrise",
      "sunset",
    ].join(","),
    timezone: "auto",
    forecast_days: "16",
  }).toString();
  const res = await fetch(url);
  if (!res.ok) throw new Error(_("Météo indisponible ({status})", { status: res.status }));
  const data = (await res.json()) as ForecastResponse;
  localStorage.setItem(CACHE_KEY, JSON.stringify({ at: Date.now(), place, data }));
  return parseForecast(data);
}

function readCache(place: WeatherPlace): ForecastResponse | null {
  try {
    const c = JSON.parse(localStorage.getItem(CACHE_KEY) ?? "null") as {
      at: number;
      place: WeatherPlace;
      data: ForecastResponse;
    } | null;
    if (!c || Date.now() - c.at > MAX_AGE) return null;
    if (c.place.latitude !== place.latitude || c.place.longitude !== place.longitude) return null;
    return c.data;
  } catch {
    return null;
  }
}

/** Prévisions fictives pour le mode démo (pas de réseau). */
export function demoForecast(today: Date): Map<DayKey, DayWeather> {
  const codes = [2, 0, 1, 61, 3, 80, 0, 2, 71, 45, 95, 1, 3, 63, 0, 2];
  const time = codes.map((_, i) => dayKey(addDays(today, i)));
  return parseForecast({
    daily: {
      time,
      weather_code: codes,
      temperature_2m_max: codes.map((_, i) => 9 + ((i * 5) % 7)),
      temperature_2m_min: codes.map((_, i) => 1 + ((i * 3) % 5)),
      precipitation_probability_max: codes.map((c) => (c >= 51 ? 70 + (c % 4) * 5 : c >= 3 ? 20 : 0)),
      precipitation_sum: codes.map((c) => (c >= 51 ? 2.4 + (c % 5) : 0)),
      wind_speed_10m_max: codes.map((_, i) => 8 + ((i * 7) % 23)),
      sunrise: time.map((d, i) => `${d}T08:${String(30 + (i % 5)).padStart(2, "0")}`),
      sunset: time.map((d, i) => `${d}T16:${String(55 + (i % 4)).padStart(2, "0")}`),
    },
  });
}

export type TempUnit = "c" | "f";

const UNIT_KEY = "rendez-vous.temp-unit";

export function savedUnit(): TempUnit {
  return localStorage.getItem(UNIT_KEY) === "f" ? "f" : "c";
}

export function saveUnit(unit: TempUnit): void {
  if (unit === "f") localStorage.setItem(UNIT_KEY, "f");
  else localStorage.removeItem(UNIT_KEY);
}

/** Prévisions (reçues en °C) dans l'unité choisie, arrondies. */
export function inUnit(days: Map<DayKey, DayWeather>, unit: TempUnit): Map<DayKey, DayWeather> {
  if (unit === "c") return days;
  const f = (c: number) => Math.round((c * 9) / 5 + 32);
  return new Map([...days].map(([key, w]) => [key, { ...w, max: f(w.max), min: f(w.min) }]));
}
