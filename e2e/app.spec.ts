import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("/");
});

test("affiche le mois courant avec les données de démo", async ({ page }) => {
  const title = new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" }).format(new Date());
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  await expect(page.getByText("Démo")).toBeAttached();
  await expect(page.getByRole("gridcell")).toHaveCount(42);
});

test("navigue entre les mois et revient à aujourd'hui", async ({ page }) => {
  const heading = page.getByRole("heading", { level: 1 });
  const current = await heading.textContent();
  await page.getByRole("button", { name: "Période suivante" }).click();
  await expect(heading).not.toHaveText(current ?? "");
  await page.getByRole("button", { name: "Aujourd'hui" }).click();
  await expect(heading).toHaveText(current ?? "");
});

test("masque un agenda depuis la barre latérale", async ({ page, viewport }) => {
  test.skip((viewport?.width ?? 0) < 720, "barre latérale en surimpression en mode étroit");
  const yoga = page.locator(".cell").getByRole("button", { name: /Yoga/ });
  await expect(yoga).toHaveCount(1);
  await page.getByLabel("Agenda de ma femme").uncheck();
  await expect(yoga).toHaveCount(0);
});

test("ouvre le détail d'une réunion avec un bouton Rejoindre", async ({ page }) => {
  if (!(await page.locator("aside").isVisible())) {
    await page.getByRole("button", { name: "Afficher ou masquer la barre latérale" }).click();
  }
  await page
    .locator("aside")
    .getByRole("button", { name: /Point hebdo équipe/ })
    .click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Rejoindre Google Meet" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});

test("passe en vue semaine et place les événements dans la grille horaire", async ({ page }) => {
  await page.keyboard.press("s");
  await expect(page.getByRole("grid", { name: "Vue de la semaine" })).toBeVisible();
  await page.getByRole("button", { name: "Période suivante" }).click();
  await page.getByRole("button", { name: "Aujourd'hui" }).click();
  const meeting = page.locator(".column").getByRole("button", { name: /Point hebdo équipe/ });
  // Demain peut tomber la semaine suivante (dimanche) : on avance si besoin.
  if ((await meeting.count()) === 0) await page.getByRole("button", { name: "Période suivante" }).click();
  await expect(meeting).toContainText("10:00 – 10:30");
});

test("vue agenda et description assainie", async ({ page }) => {
  await page.getByRole("radio", { name: /Agenda/ }).click();
  await page
    .getByLabel("Agenda", { exact: true })
    .getByRole("button", { name: /Atelier planification/ })
    .click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("link", { name: "Document de travail" })).toBeVisible();
  await expect(dialog.locator("img")).toHaveCount(0);
  await expect(dialog.getByText("bilan du sprint")).toBeVisible();
});

test("la vue choisie est retenue au rechargement", async ({ page }) => {
  await page.keyboard.press("j");
  await expect(page.getByRole("grid", { name: "Vue du jour" })).toBeVisible();
  await page.reload();
  await expect(page.getByRole("grid", { name: "Vue du jour" })).toBeVisible();
});

test("crée, modifie puis supprime un événement", async ({ page }) => {
  await page.getByRole("button", { name: "Nouvel événement" }).click();
  const editor = page.getByRole("dialog");
  await editor.getByLabel("Titre").fill("Coiffeur");
  await editor.getByLabel("Date de début").fill("2026-12-16");
  await editor.getByLabel("Heure de début").fill("14:00");
  await editor.getByRole("button", { name: "Créer" }).click();
  await expect(editor).toBeHidden();

  await page.getByRole("radio", { name: /Agenda/ }).click();
  await page.getByRole("button", { name: "Changer de date" }).click();
  await page.locator("#date-jump input[type=date]").fill("2026-12-16");
  const item = page.getByLabel("Agenda", { exact: true }).getByRole("button", { name: /Coiffeur/ });
  await expect(item).toContainText("14:00 – 15:00");

  await item.click();
  await page.getByRole("dialog").getByRole("button", { name: "Modifier" }).click();
  await page.getByRole("dialog").getByLabel("Titre").fill("Coiffeur (déplacé)");
  await page.getByRole("dialog").getByRole("button", { name: "Enregistrer" }).click();
  const renamed = page.getByLabel("Agenda", { exact: true }).getByRole("button", { name: /Coiffeur \(déplacé\)/ });
  await expect(renamed).toBeVisible();

  await renamed.click();
  await page.getByRole("dialog").getByRole("button", { name: "Modifier" }).click();
  await page.getByRole("button", { name: "Supprimer l'événement" }).click();
  await page.getByRole("button", { name: "Supprimer", exact: true }).click();
  await expect(renamed).toHaveCount(0);
});

test("l'agenda de ma femme est en lecture seule", async ({ page }) => {
  await page.getByRole("radio", { name: /Agenda/ }).click();
  await page.getByLabel("Agenda", { exact: true }).getByRole("button", { name: /Yoga/ }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("button", { name: "Modifier" })).toHaveCount(0);
});

test("saute à un mois précis depuis le titre", async ({ page }) => {
  await page.keyboard.press("m");
  await page.getByRole("button", { name: "Changer de date" }).click();
  await page.getByRole("button", { name: "Année suivante" }).click();
  await page.getByRole("button", { name: "mars" }).click();
  const year = new Date().getFullYear() + 1;
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(`mars ${year}`);
});

test("la barre latérale se masque en fenêtre étroite", async ({ page }) => {
  await page.setViewportSize({ width: 1200, height: 800 });
  await expect(page.locator("aside")).toBeVisible();
  await page.setViewportSize({ width: 600, height: 800 });
  await expect(page.locator("aside")).toBeHidden();
  await page.setViewportSize({ width: 1200, height: 800 });
  await expect(page.locator("aside")).toBeVisible();
});
