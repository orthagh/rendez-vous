# Architecture

## Vue d'ensemble

```
            ┌──────────────── src/ (Svelte 5) ────────────────┐
            │ vues Mois/Semaine/Jour/Agenda, barre latérale   │
            └───────────────┬─────────────────────────────────┘
                            │ commandes Tauri (IPC)
            ┌───────────────▼──── src-tauri/ ─────────────────┐
            │ assemblage, commandes, zone de notification,    │
            │ notifications, mise à jour                      │
            └───┬───────────────────┬─────────────────────┬───┘
                │                   │                     │
      ┌─────────▼────────┐ ┌────────▼─────────┐ ┌─────────▼──────────┐
      │ rdv-provider-*   │ │ rdv-core          │ │ rdv-store-sqlite   │
      │ (Google, demain  │─▶ domaine + ports   ◀─│ cache local        │
      │ CalDAV, Graph…)  │ │ rappels, visios,  │ │ (hors ligne)       │
      └──────────────────┘ │ sync              │ └────────────────────┘
                           └───────────────────┘
```

`rdv-core` ne fait aucune entrée/sortie. Il définit les **ports** :

| Port               | Rôle                                                                | Adaptateurs                                                             |
| ------------------ | ------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| `CalendarProvider` | lister les agendas, sync incrémentale, créer / modifier / supprimer | Google (M1) ; CalDAV, Microsoft Graph, ICS en lecture seule (plus tard) |
| `EventStore`       | cache local, source de vérité de l'affichage                        | SQLite ; mémoire (tests)                                                |
| `Notifier`         | afficher un rappel                                                  | notifications Windows (M2)                                              |
| `SecretStore`      | jetons OAuth                                                        | Gestionnaire d'identification Windows (M1)                              |

Ajouter un fournisseur = un crate `rdv-provider-xxx` qui implémente
`CalendarProvider`, sans toucher au cœur ni à l'interface.

## Décisions

- **Données en local d'abord** : l'interface lit le cache SQLite ; la sync
  tourne en tâche de fond (minuteur, retour au premier plan, sortie de veille).
  Les notifications « push » de Google exigent un webhook public : inadaptées
  à une appli de bureau.
- **Sync incrémentale** : `syncToken` Google ; s'il expire (410), le moteur
  relance une sync complète et purge l'agenda local.
- **Identifiants d'agenda préfixés par le compte** (`compte::agenda`) : un
  agenda partagé visible depuis deux comptes reste distinct.
- **Visios** : `conferenceData` en priorité, sinon lien Meet / Zoom / Teams /
  Jitsi / Webex trouvé dans le lieu ou la description. HTTPS uniquement. Une
  nouvelle visio Meet utilise un `requestId` unique par événement.
- **Conflits d'écriture** : `etag` envoyé en `If-Match` ; en cas de 412,
  l'utilisateur choisit.
- **OAuth Google** : client « application de bureau », redirection loopback
  (`127.0.0.1`, port éphémère) et PKCE S256. L'appli doit être publiée « In
  production » (même non vérifiée), sinon le jeton de rafraîchissement
  expire au bout de 7 jours. Mise en place : [GOOGLE.md](GOOGLE.md).
- **Jetons** : jeton de rafraîchissement dans le Gestionnaire
  d'identification Windows, jeton d'accès en mémoire seulement. Un 401
  déclenche un renouvellement puis un seul nouvel essai.
- **Synchronisation** : au démarrage, toutes les 5 minutes, au retour de
  la fenêtre au premier plan et après l'ajout d'un compte. Historique de
  400 jours à la première synchronisation, puis `syncToken`. Les
  répétitions sont dépliées par Google (`singleEvents=true`).
- **TLS** : rustls avec le fournisseur aws-lc-rs (échange de clés hybride
  post-quantique) et vérification par le magasin de certificats Windows.
- **Descriptions** : HTML assaini par DOMPurify (liens, gras, listes ; ni
  script, ni style, ni image). Les liens s'ouvrent dans le navigateur, en
  `http(s)` uniquement.

## Feuille de route

| Jalon                       | Contenu                                                                                                                                                                                                                                   | État |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- |
| **M0 Socle**                | workspace, cœur et ports, cache SQLite, mapping Google, interface Mois (démo), CI, scans sécurité, release                                                                                                                                | ✅   |
| **M1 Lecture**              | OAuth multi-comptes, client Google, sync incrémentale, vues Semaine / Jour / Agenda, mini-calendrier, couleurs et bascule d'agendas, assainissement HTML                                                                                  | ✅   |
| **M2 Ne plus rien oublier** | notifications Windows avec « Rejoindre » ✅, icône du jour ✅, mise à jour automatique silencieuse ✅ — reste : zone de notification, lancement au démarrage, prochaine réunion dans le menu de l’icône                                                  |      |
| **M3 Écriture**             | éditeur (créer, modifier, supprimer), création en traçant un créneau, visio Meet à la création, occurrence seule d'une répétition ✅ — reste : déplacer par glisser-déposer, séries (les suivantes / toutes), file d'écritures hors ligne | 🟡   |
| **M4 Confort**              | recherche, raccourcis clavier, vues Trimestre et Année, météo (Open-Meteo) ✅ — reste : saisie en langage naturel (français), import / export .ics, double fuseau                                                                         | 🟡   |
| Plus tard                   | CalDAV, Microsoft Graph, build Linux                                                                                                                                                                                                      |      |
