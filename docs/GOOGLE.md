# Connecter Google

Rendez-vous parle directement à l'API Google Agenda, avec ton propre client
OAuth : aucune donnée ne passe par un serveur tiers. Il faut le créer une
fois (une dizaine de minutes), puis connecter chaque compte depuis l'appli.

## 1. Créer le projet et activer l'API

1. Ouvre <https://console.cloud.google.com/> avec ton compte **perso** et
   crée un projet, par exemple « Rendez-vous ».
2. **API et services → Bibliothèque** : active **Google Calendar API**.

## 2. Écran de consentement (Google Auth Platform)

1. **Branding** : nom de l'appli « Rendez-vous », ton adresse comme
   adresse d'assistance et de contact.
2. **Audience** : type d'utilisateur **Externe**. C'est ce qui permet de
   connecter un compte Gmail et un compte Google Workspace.
3. Toujours dans **Audience**, clique sur **Publier l'application** pour
   passer en **En production**. En mode « Test », Google fait expirer
   l'accès au bout de 7 jours.
4. **Accès aux données** (facultatif) : ajoute les portées
   `.../auth/calendar.events` et `.../auth/calendar.calendarlist.readonly`.

L'appli n'est pas vérifiée par Google, et n'a pas besoin de l'être pour un
usage personnel (jusqu'à 100 utilisateurs). À la connexion, Google affiche
« Google n'a pas validé cette application » : clique sur **Paramètres
avancés**, puis sur **Accéder à Rendez-vous**.

## 3. Créer le client « Application de bureau »

1. **Clients → Créer un client** → type **Application de bureau**.
2. Télécharge le fichier JSON du client.
3. Enregistre-le sous ce nom exact :

   ```text
   %APPDATA%\app.rendez-vous.desktop\google-client.json
   ```

   L'écran d'accueil de l'appli affiche ce chemin et propose un bouton
   **Ouvrir le dossier**.

## 4. Connecter les comptes

Dans Rendez-vous : **Connecter un compte Google**, une fois par compte
(pro, perso). Le navigateur s'ouvre ; une fois l'accès accordé, la
synchronisation démarre. Les agendas partagés avec un compte, comme celui de
ta conjointe partagé sur ton compte perso, apparaissent sous ce compte.

- Le jeton d'accès est rangé dans le **Gestionnaire d'identification
  Windows** (entrée « Rendez-vous »), jamais dans un fichier.
- Les portées demandées sont la liste des agendas (lecture) et les
  événements (lecture et écriture, utilisée à partir du jalon M3).
- Retirer un compte depuis la barre latérale révoque l'accès chez Google et
  efface les données locales du compte.

## Compte Google Workspace (pro)

Si l'administrateur bloque les applications non configurées, la connexion du
compte pro échoue (« accès bloqué »). Il doit alors approuver l'ID client
(console d'administration → **Sécurité → Commandes des API → Contrôle des
accès des applications**). Sinon, crée le projet avec le compte pro et
connecte le compte perso comme utilisateur externe.

## Builds de release

Le workflow de release intègre le client à l'installeur si les secrets
`RDV_GOOGLE_CLIENT_ID` et `RDV_GOOGLE_CLIENT_SECRET` sont définis dans le
dépôt :

```powershell
gh secret set RDV_GOOGLE_CLIENT_ID --repo orthagh/rendez-vous
gh secret set RDV_GOOGLE_CLIENT_SECRET --repo orthagh/rendez-vous
```

Pour un client de type « Application de bureau », Google ne considère pas
le secret comme confidentiel (il est lisible dans tout exécutable). Il reste
quand même hors du dépôt. Le fichier `google-client.json`, s'il est présent,
est prioritaire sur le client intégré.
