# Sécurité

## Signaler une vulnérabilité

Merci d'utiliser le signalement privé de GitHub (onglet **Security** →
**Report a vulnerability**) plutôt qu'une issue publique.

## Principes appliqués

- **Jetons OAuth** : stockés dans le Gestionnaire d'identification Windows,
  jamais dans la base locale ni dans les journaux.
- **Webview** : CSP stricte, aucun contenu distant chargé, permissions Tauri
  minimales (ouverture de liens limitée à `https://`).
- **Contenu des événements** : les descriptions HTML venant des agendas sont
  assainies avant affichage ; les liens de visio ne sont ouverts que s'ils
  sont en HTTPS.
- **Chaîne d'approvisionnement** : actions GitHub épinglées par SHA,
  `cargo-deny` (vulnérabilités, licences, sources), OSV-Scanner, revue des
  dépendances sur chaque PR, SBOM et attestation de provenance à chaque
  release.
- **Mises à jour** : signées (clé Tauri). L'installeur n'est pas signé par
  un certificat Authenticode : Windows SmartScreen affiche un avertissement
  au premier lancement.
