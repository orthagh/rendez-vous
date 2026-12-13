import { describe, expect, it } from "vitest";
import { demoForecast, demoPlaces, describeWeather, inUnit, parseForecast, placeDetail, weatherTitle } from "./weather";

describe("météo", () => {
  it("traduit les codes de l'OMS", () => {
    expect(describeWeather(0).kind).toBe("sun");
    expect(describeWeather(2).kind).toBe("partly");
    expect(describeWeather(48).kind).toBe("fog");
    expect(describeWeather(81)).toEqual({ kind: "rain", label: "Averses" });
    expect(describeWeather(73).kind).toBe("snow");
    expect(describeWeather(96).kind).toBe("storm");
  });

  it("lit la réponse d'Open-Meteo et arrondit les températures", () => {
    const days = parseForecast({
      daily: {
        time: ["2026-12-14", "2026-12-15"],
        weather_code: [3, 61],
        temperature_2m_max: [8.6, 11.2],
        temperature_2m_min: [-0.4, 4.5],
      },
    });
    const first = days.get("2026-12-14");
    expect(first).toEqual({ kind: "cloud", label: "Couvert", max: 9, min: 0 });
    expect(weatherTitle(days.get("2026-12-15") ?? (first as never))).toBe("Pluie, 11° / 5°");
    expect(parseForecast({}).size).toBe(0);
  });

  it("convertit en Fahrenheit à l'affichage", () => {
    const c = new Map([["2026-12-14", { kind: "sun" as const, label: "Ensoleillé", max: 20, min: -10 }]]);
    expect(inUnit(c, "c")).toBe(c);
    expect(inUnit(c, "f").get("2026-12-14")).toMatchObject({ max: 68, min: 14 });
  });

  it("fournit 16 jours en démo à partir d'aujourd'hui", () => {
    expect(demoForecast(new Date(2026, 11, 13)).size).toBe(16);
  });

  it("distingue les homonymes par département, région et pays", () => {
    expect(placeDetail({ name: "Saint-Martin", admin2: "Gers", admin1: "Occitanie", country: "France" })).toBe(
      "Gers, Occitanie, France",
    );
    expect(placeDetail({ name: "Paris", admin2: "Paris", admin1: "Île-de-France", country: "France" })).toBe(
      "Île-de-France, France",
    );
    expect(demoPlaces("sAint").map((p) => p.name)).toEqual(["Saint-Malo", "Saint-Martin"]);
    expect(demoPlaces("s")).toEqual([]);
  });
});
