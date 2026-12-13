import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("/");
});

test("affiche le mois courant avec les données de démo", async ({ page }) => {
  const title = new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" }).format(new Date());
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  await expect(page.getByText("Démo")).toBeVisible();
  await expect(page.getByRole("gridcell")).toHaveCount(42);
});

test("navigue entre les mois et revient à aujourd'hui", async ({ page }) => {
  const heading = page.getByRole("heading", { level: 1 });
  const current = await heading.textContent();
  await page.getByRole("button", { name: "Mois suivant" }).click();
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
