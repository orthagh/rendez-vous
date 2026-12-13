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
  // Événements de l'agenda « femme » visibles dans la vue mois.
  const hers = page.locator(".cell").getByRole("button", { name: /Yoga|Sortie d'école|Marché|Cinéma/ });
  await expect(hers).not.toHaveCount(0);
  await page.getByLabel("Agenda de ma femme").uncheck();
  await expect(hers).toHaveCount(0);
});

test("ouvre le détail d'une réunion avec un bouton Rejoindre", async ({ page }) => {
  if (!(await page.locator("aside").isVisible())) {
    await page.getByRole("button", { name: "Afficher la barre latérale" }).click();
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

test("recherche, sans accents, et description assainie", async ({ page }) => {
  await page.getByRole("searchbox", { name: "Rechercher un événement" }).fill("atelier planif");
  await page
    .getByLabel("Résultats de recherche")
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

  await page.getByRole("searchbox", { name: "Rechercher un événement" }).fill("coiffeur");
  const results = page.getByLabel("Résultats de recherche");
  const item = results.getByRole("button", { name: /Coiffeur/ });
  await expect(item).toContainText("14:00 – 15:00");

  await item.click();
  await page.getByRole("dialog").getByRole("button", { name: "Modifier" }).click();
  await page.getByRole("dialog").getByLabel("Titre").fill("Coiffeur (déplacé)");
  await page.getByRole("dialog").getByRole("button", { name: "Enregistrer" }).click();
  const renamed = results.getByRole("button", { name: /Coiffeur \(déplacé\)/ });
  await expect(renamed).toBeVisible();

  await renamed.click();
  await page.getByRole("dialog").getByRole("button", { name: "Modifier" }).click();
  await page.getByRole("button", { name: "Supprimer l'événement" }).click();
  await page.getByRole("button", { name: "Supprimer", exact: true }).click();
  await expect(renamed).toHaveCount(0);
});

test("l'agenda de ma femme est en lecture seule", async ({ page }) => {
  await page.getByRole("searchbox", { name: "Rechercher un événement" }).fill("yoga");
  await page.getByLabel("Résultats de recherche").getByRole("button", { name: /Yoga/ }).click();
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

test("vues trimestre et année", async ({ page }) => {
  await page.keyboard.press("r");
  await expect(page.getByLabel("Vue du trimestre")).toBeVisible();
  await expect(page.getByLabel("Vue du trimestre").locator("section")).toHaveCount(3);
  await page.keyboard.press("a");
  const year = page.getByLabel("Vue de l'année");
  await expect(year.locator("section")).toHaveCount(12);
  // Un jour de l'année ouvre la vue Jour.
  await year.getByRole("button", { name: /15 janvier/ }).click();
  await expect(page.getByRole("grid", { name: "Vue du jour" })).toBeVisible();
});

test("les lieux de travail restent discrets", async ({ page }) => {
  await page.keyboard.press("s");
  await expect(
    page
      .getByRole("grid", { name: "Vue de la semaine" })
      .getByTitle(/Lieu de travail/)
      .first(),
  ).toBeVisible();
  // Pas de bandeau « Journée » pour eux.
  await expect(page.locator(".allday").getByRole("button", { name: /Bureau|Domicile/ })).toHaveCount(0);
});

test("trace un créneau à la souris pour créer un événement", async ({ page }) => {
  await page.keyboard.press("j");
  const column = page.locator(".column").first();
  await column.scrollIntoViewIfNeeded();
  const box = await column.boundingBox();
  if (!box) throw new Error("colonne introuvable");
  // 48 px par heure : de 14:00 à 16:00, à partir du haut de la colonne.
  await page.mouse.move(box.x + 20, box.y + 14 * 48 + 2);
  await page.mouse.down();
  await page.mouse.move(box.x + 20, box.y + 15 * 48, { steps: 4 });
  await page.mouse.move(box.x + 20, box.y + 16 * 48 + 2, { steps: 4 });
  await page.mouse.up();
  const editor = page.getByRole("dialog");
  await expect(editor.getByLabel("Heure de début")).toHaveValue("14:00");
  await expect(editor.getByLabel("Heure de fin")).toHaveValue("16:00");
});

test("replie les agendas d'un compte", async ({ page, viewport }) => {
  test.skip((viewport?.width ?? 0) < 720, "barre latérale en surimpression en mode étroit");
  const perso = page.getByLabel("Perso", { exact: true });
  await expect(perso).toBeVisible();
  await page.getByRole("button", { name: "moi@example.com", exact: true }).click();
  await expect(perso).toBeHidden();
  await page.reload();
  await expect(perso).toBeHidden();
  await page.getByRole("button", { name: "moi@example.com", exact: true }).click();
  await expect(perso).toBeVisible();
});

test("le mini-calendrier marque d'un point par agenda tous les jours occupés", async ({ page, viewport }) => {
  test.skip((viewport?.width ?? 0) < 720, "barre latérale en surimpression en mode étroit");
  // Vue Jour : seul aujourd'hui est chargé dans la grille, les points couvrent le mois.
  await page.keyboard.press("j");
  const mini = page.getByLabel("Mini-calendrier");
  await expect.poll(() => mini.locator(".day:has(.dots span)").count()).toBeGreaterThan(3);
  // Un point par agenda : le Week-end chez les parents (Perso) et le reste.
  await expect.poll(() => mini.locator(".dots:has(span + span)").count()).toBeGreaterThan(0);
});

test("affiche la météo des jours à venir et laisse choisir la ville dans les préférences", async ({ page }) => {
  await page.keyboard.press("s");
  const badges = page.getByRole("grid", { name: "Vue de la semaine" }).getByRole("button", { name: /\d+° \/ -?\d+°/ });
  // Détail au clic : pluie, vent, soleil ; Échap le referme.
  await badges.first().click();
  const detail = page.getByRole("dialog", { name: /^Météo du / });
  await expect(detail).toBeVisible();
  await expect(detail).toContainText("Vent");
  await expect(detail).toContainText(/Soleil\s*08:\d\d – 16:\d\d/);
  await page.keyboard.press("Escape");
  await expect(detail).toBeHidden();
  await expect(badges.first()).toBeVisible();

  await page.keyboard.press("Control+,");
  const prefs = page.getByRole("dialog", { name: "Préférences" });
  await expect(prefs.getByRole("button", { name: "Ajouter un compte Google" })).toBeVisible();
  await prefs.getByRole("button", { name: "Ne plus afficher" }).click();
  await expect(badges).toHaveCount(0);

  // Autocomplétion : suggestions dès 2 lettres, choix au clavier.
  const city = prefs.getByRole("combobox", { name: "Ville pour la météo" });
  await city.fill("Sai");
  await expect(prefs.getByRole("listbox", { name: "Villes proposées" }).getByRole("option")).toHaveCount(2);
  await city.press("ArrowDown");
  await expect(
    prefs.getByRole("listbox", { name: "Villes proposées" }).getByRole("option", { name: /Saint-Martin/ }),
  ).toHaveAttribute("aria-selected", "true");
  await city.press("Enter");
  await expect(prefs.getByText("Saint-Martin", { exact: true })).toBeVisible();
  await expect(prefs.getByText("Gers, Occitanie, France")).toBeVisible();
  // °F : les températures sont converties à l'affichage.
  await prefs.getByRole("radio", { name: "Fahrenheit" }).click();
  await prefs.getByRole("button", { name: "Fermer" }).click();
  await expect(prefs).toBeHidden();
  await expect(badges.first()).toHaveAccessibleName(/[4-9]\d° \/ [2-9]\d°/);
});

test("retire un compte depuis les préférences", async ({ page, viewport }) => {
  test.skip((viewport?.width ?? 0) < 720, "barre latérale en surimpression en mode étroit");
  await page.getByRole("button", { name: "Préférences" }).click();
  const prefs = page.getByRole("dialog", { name: "Préférences" });
  await prefs.getByRole("button", { name: "Retirer le compte pro@example.com" }).click();
  await prefs.getByRole("button", { name: "Retirer", exact: true }).click();
  await expect(prefs.getByText("pro@example.com")).toHaveCount(0);
});

test("impose le thème sombre ou clair depuis les préférences", async ({ page }) => {
  await page.keyboard.press("Control+,");
  const prefs = page.getByRole("dialog", { name: "Préférences" });
  await prefs.getByRole("radio", { name: "Sombre" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.keyboard.press("Control+,");
  await expect(prefs.getByRole("radio", { name: "Sombre" })).toHaveAttribute("aria-checked", "true");
  await prefs.getByRole("radio", { name: "Automatique" }).click();
  await expect(page.locator("html")).not.toHaveAttribute("data-theme", /./);
});

test("change la couleur d'accent et affiche le jour dans l'icône", async ({ page }) => {
  // Icône du jour : favicon dans le navigateur, icône de fenêtre dans l'appli.
  await expect(page.locator('link[rel="icon"]')).toHaveAttribute("href", /^data:image\/png/);

  await page.keyboard.press("Control+,");
  const prefs = page.getByRole("dialog", { name: "Préférences" });
  await prefs.getByRole("radio", { name: "Violet" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-accent", "purple");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-accent", "purple");
  await page.keyboard.press("Control+,");
  await prefs.getByRole("radio", { name: "Bleu" }).click();
  await expect(page.locator("html")).not.toHaveAttribute("data-accent", /./);
});

test("zoome la grille horaire avec Ctrl+molette", async ({ page }) => {
  await page.keyboard.press("s");
  const grid = page.getByRole("grid", { name: "Vue de la semaine" });
  const height = () => grid.evaluate((g) => Number.parseFloat(getComputedStyle(g).getPropertyValue("--hour")));
  expect(await height()).toBe(48);
  const box = await grid.locator(".scroll").boundingBox();
  if (!box) throw new Error("grille introuvable");
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.keyboard.down("Control");
  await page.mouse.wheel(0, -300);
  await page.keyboard.up("Control");
  await expect.poll(height).toBeGreaterThan(48);
  // Gardé d'une session à l'autre.
  const zoomed = await height();
  await page.reload();
  await page.keyboard.press("s");
  await expect.poll(height).toBe(zoomed);
});

test("affiche un événement sur plusieurs jours en une seule barre", async ({ page }) => {
  await page.keyboard.press("s");
  const grid = page.getByRole("grid", { name: "Vue de la semaine" });
  const conges = grid.getByRole("button", { name: "Congés", exact: true });
  // Les congés tombent dans les trois semaines à venir, selon le jour.
  for (let i = 0; i < 3 && (await conges.count()) === 0; i++) await page.keyboard.press("PageDown");
  await expect(conges).toHaveCount(1);
  await expect(conges).toHaveAttribute("title", /^Congés, \d+/);
});

test("replie tout le bloc Agendas", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name === "narrow", "barre latérale masquée en fenêtre étroite");
  const toggle = page.getByRole("button", { name: "Agendas", exact: true });
  await expect(page.getByRole("checkbox", { name: "Travail" })).toBeVisible();
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await expect(page.getByRole("checkbox", { name: "Travail" })).toHaveCount(0);
  await page.reload();
  await expect(page.getByRole("checkbox", { name: "Travail" })).toHaveCount(0);
  await toggle.click();
  await expect(page.getByRole("checkbox", { name: "Travail" })).toBeVisible();
});

test("en vue mois, le mini-calendrier ne met en avant qu'une semaine", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name === "narrow", "barre latérale masquée en fenêtre étroite");
  const mini = page.getByLabel("Mini-calendrier");
  await page.keyboard.press("m");
  await expect(mini.locator(".day.in-view")).toHaveCount(7);
  await page.keyboard.press("PageDown");
  await expect(mini.locator(".day.in-view")).toHaveCount(7);
  await page.keyboard.press("j");
  await expect(mini.locator(".day.in-view")).toHaveCount(1);
});

test("« +n autres » montre la journée dans une bulle", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name === "narrow", "pastilles seules en fenêtre étroite");
  await page.keyboard.press("m");
  const more = page.getByRole("button", { name: /^\+\d+ autres?$/ }).first();
  await more.click();
  const pop = page.locator(".day-popover:popover-open");
  await expect(pop).toBeVisible();
  // On reste en vue mois, et la bulle ne liste que ce que la case cache.
  await expect(page.getByRole("grid", { name: "Vue mensuelle" })).toBeVisible();
  const n = Number((await more.textContent())?.match(/\d+/)?.[0]);
  await expect(pop.locator(".event")).toHaveCount(n);
  await pop.locator(".event").first().click();
  await expect(pop).toHaveCount(0);
});

test("propose de redémarrer quand une mise à jour est prête", async ({ page }) => {
  await page.goto("/?update");
  const banner = page.getByRole("status", { name: "Mise à jour disponible" });
  await expect(banner).toContainText("Rendez-vous 9.9.9 est prête");
  await banner.getByRole("button", { name: "Plus tard" }).click();
  await expect(banner).toHaveCount(0);
});

test("montre la progression du téléchargement de la mise à jour", async ({ page }) => {
  await page.goto("/?update=download");
  const banner = page.getByRole("status", { name: "Mise à jour disponible" });
  await expect(banner).toContainText("Téléchargement de Rendez-vous 9.9.9");
  await expect(banner.getByRole("progressbar")).toBeVisible();
  // Fin du téléchargement : la barre laisse place à « Redémarrer ».
  await expect(banner.getByRole("button", { name: "Redémarrer" })).toBeVisible();
  await expect(banner.getByRole("progressbar")).toHaveCount(0);
});

test("change de langue dans les préférences", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name === "narrow", "libellés courts en fenêtre étroite");
  await page.keyboard.press("Control+,");
  await page.getByRole("combobox", { name: "Langue" }).selectOption("en");
  // L'interface se recharge en anglais, préférences rouvertes.
  const prefs = page.getByRole("dialog", { name: "Preferences" });
  await expect(prefs).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await prefs.getByRole("button", { name: "Close" }).click();
  await expect(page.getByRole("button", { name: "Today", exact: true })).toBeVisible();
  await expect(page.getByRole("radio", { name: "Week" })).toBeVisible();
  // Raccourci de la vue semaine en anglais : W.
  await page.keyboard.press("w");
  await expect(page.getByRole("grid", { name: "Week view" })).toBeVisible();

  await page.keyboard.press("Control+,");
  await page.getByRole("combobox", { name: "Language" }).selectOption("pt_BR");
  await expect(page.getByRole("dialog", { name: "Preferências" })).toBeVisible();
  await page.getByRole("combobox", { name: "Idioma" }).selectOption("system");
  await expect(page.getByRole("dialog", { name: "Préférences" })).toBeVisible();
});
