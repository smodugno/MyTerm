---
title: Un menu d’onglet, des liens dans le terminal, ZMODEM et la journalisation par session
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: Menu d’onglet avec Disconnect, liens montrant leur vraie adresse, ZMODEM, journaux par session, mots de passe SSH mémorisés et correctif known_hosts.
source: c2866611fc79
---

Tout ceci est arrivé dans main le 1er décembre 2026. Les nouveautés sont des premières étapes, marquées partielles. Tout est dans la [préversion f1fe4e2 du 1er décembre](https://github.com/smodugno/MyTerm/releases/tag/preview-f1fe4e2).

## Ajouté

### Un menu sur chaque onglet

Clic droit sur un onglet, ou Shift+F10 dessus ([#57](https://github.com/smodugno/MyTerm/pull/57)) :

- **Duplicate**, **Rename** (⌘⇧R sous macOS, Ctrl+Shift+F2 ailleurs), **Edit session**, **Open Files**, **Split right**, **Copy SSH command**.
- **Disconnect** coupe la connexion mais garde l’onglet et sa sortie. Seuls R ou le bouton Reconnect reconnectent.
- **Close other tabs**, ou ceux de gauche ou de droite. Les hôtes PROD sont toujours nommés.
- Faites glisser les onglets pour les réordonner, ou utilisez Move tab left et right.

### Liens dans le terminal et marques de commande

Les liens OSC 8 (`ls --hyperlink`, `gcc`, `git`) montrent leur vraie adresse avant toute ouverture ([#53](https://github.com/smodugno/MyTerm/pull/53)). Les liens web s’ouvrent par ⌘-clic ou Ctrl-clic ; les liens ssh, mailto et rdp demandent d’abord ; les liens javascript et data ne s’ouvrent jamais. Avec les marques OSC 133 du shell, vous sautez d’une invite à l’autre, les commandes en échec sont marquées, et **Copy last command output** est disponible ([réglage du shell](https://github.com/smodugno/MyTerm/blob/main/docs/user/LINKS_AND_PROMPTS.md)).

### Journalisation, ZMODEM et mots de passe

- L’éditeur de session a un onglet **Logging** : journaliser automatiquement ou jamais, dossier, nom de fichier avec aperçu en direct, ajout ou nouveau fichier, texte brut ou octets bruts, horodatage. La saisie n’est jamais journalisée. **Edit → Save output to file** ou **as HTML** enregistre le défilement ([#58](https://github.com/smodugno/MyTerm/pull/58)).
- Lancez `sz` ou `rz` sur un serveur, un commutateur ou une console série, et le volet propose de recevoir ou d’envoyer des fichiers par le terminal lui-même ([#60](https://github.com/smodugno/MyTerm/pull/60)). Les fichiers reçus ne remplacent jamais des fichiers existants.
- Avec le ssh système par défaut sous macOS et Linux, une demande de mot de passe affiche une carte avec **Remember this password**, jamais cochée par défaut ([#25](https://github.com/smodugno/MyTerm/pull/25)). Comme dans MobaXterm, la session enregistrée se connecte ensuite d’elle-même, mais seulement à un hôte déjà présent dans known_hosts.

### X11 et le site

- X11 utilise un XQuartz en cours d’exécution juste après son installation, sans fermer la session, et propose **Start XQuartz**. Les notes du volet ne cachent plus le terminal ([#62](https://github.com/smodugno/MyTerm/pull/62)).
- Le site a des [articles](/articles/), des guides dans la [documentation](/docs/guides/) et une page [Comparer](/alternatives) avec 12 outils, dont mRemoteNG, Remmina, WindTerm et electerm ([#64](https://github.com/smodugno/MyTerm/pull/64), [#68](https://github.com/smodugno/MyTerm/pull/68)). Le nom du menu des langues contient désormais son texte visible, ce que Lighthouse signalait ([#65](https://github.com/smodugno/MyTerm/pull/65)).

## Corrigé

- **Windows : une connexion ouverte pendant que MyTerm enregistrait known_hosts pouvait échouer.** Les écritures verrouillent désormais un fichier à part et remplacent known_hosts en une seule étape, et un known_hosts illisible arrête la connexion au lieu de compter comme « aucun hôte connu » ([#67](https://github.com/smodugno/MyTerm/pull/67)). La CI Windows l’a trouvé.
- L’éditeur de session défile de nouveau, les champs de texte acceptent un clic n’importe où dans leur cadre, et « Edit selected session » de la palette fonctionne ([#57](https://github.com/smodugno/MyTerm/pull/57)).
- La sortie enregistrée ne contient jamais les marques de commande cachées ([03be1dc](https://github.com/smodugno/MyTerm/commit/03be1dc)).

## Pas encore testé

Vu à l’écran sous macOS : les liens du terminal, le menu d’onglet, Rename et Disconnect depuis ce menu, et la fermeture des onglets de gauche ou de droite. Pas encore vu à l’écran : le glisser des onglets, ⌘⇧R, l’onglet Logging, Save output, la barre de notes X11, la carte ZMODEM et la carte de mémorisation du mot de passe. Pas testé : les postes Windows et Linux, ZMODEM sur un vrai Telnet, Disconnect face à un vrai hôte, les mots de passe mémorisés avec le ssh système de Windows (inchangé, il demande toujours dans le terminal).

Vous l’avez essayé ? Dites-nous ce qui a marché dans un [ticket](https://github.com/smodugno/MyTerm/issues).
