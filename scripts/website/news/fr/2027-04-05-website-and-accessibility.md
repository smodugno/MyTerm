---
title: Le site web, et l’accessibilité dans l’application et sur le site
slug: website-and-accessibility
publish: 2027-04-05
summary: Comment MyTerm.org est construit (statique, CSP stricte, Google Analytics) et ce que MyTerm fait pour le clavier et le contraste, y compris ce qui manque.
image: assets/crops/hosts-theme-high-contrast.png
image_alt: Cartes d’hôtes dans le thème à contraste élevé, avec les étiquettes d’environnement.
image_full: assets/shots1120/hosts-high-contrast.png
image_caption: Cartes d’hôtes dans le thème High contrast. Données de démonstration fictives.
source: e8a93d3157e4
---

Ce site a été mis en ligne le 28 novembre 2026 ([b10c857](https://github.com/smodugno/MyTerm/commit/b10c857)). Il suit les règles de l’application : rien de caché, rien d’affirmé hors du dépôt.

## Comment le site est construit

Le site est du HTML et du CSS servis par Cloudflare Pages, avec quelques petits scripts maison : l’un remplit les boutons de téléchargement depuis l’API GitHub Releases, un autre ouvre les captures d’écran dans une visionneuse, et un troisième charge Google Analytics. Il n’y a ni polices web ni frameworks. Google Tag Manager et Google Analytics comptent les visites sur chaque page, avec des cookies, sauf si vous vous y opposez sur la [page de confidentialité](/privacy#analytics) ou si votre navigateur envoie Global Privacy Control ; les fonctions publicitaires sont désactivées. La seule autre requête vers un autre site est la liste des releases depuis `api.github.com` sur les pages Download et Releases. Les en-têtes de réponse fixent une Content Security Policy stricte (`default-src 'none'` ; scripts, styles et images de ce site, plus les scripts de balises et d’analyse d’audience de Google, aucun script inline). La page de confidentialité dit exactement cela.

Quelques règles le gardent honnête ([680e9db](https://github.com/smodugno/MyTerm/commit/680e9db)) :

- Une seule phrase décrit partout l’état des releases. Le 28 novembre, c’était « il n’existe pas encore de release signée » ; depuis le 3 décembre, elle nomme la première version candidate et indique quels builds sont signés. Les préversions sont présentées comme des builds de test, jamais comme des téléchargements d’une release.
- Les tableaux de fonctions viennent de `docs/features.toml`, et la liste des changements de `CHANGELOG.md`.
- Les pages portent une ligne « Last updated » datée.
- Le journal de développement est généré depuis l’historique git, avec un lien vers chaque commit.

## L’accessibilité sur le site

La refonte du 28 novembre ([64b9ce2](https://github.com/smodugno/MyTerm/commit/64b9ce2)) a rendu les captures d’écran lisibles. Les fenêtres sont à l’échelle 1:1, les détails à taille naturelle, et chaque image s’ouvre dans une visionneuse utilisable au clavier. Sans JavaScript, c’est un lien vers le PNG. Le texte courant fait 17 px, avec des lignes d’environ 68 caractères. Il y a un lien d’évitement, le thème clair correspond au sombre, le menu mobile est un élément de divulgation natif, et rien ne défile latéralement à 375 px de large. Les liens du pied de page ont des cibles de 24 px, et ce qui est inutilisable est du texte, pas un faux bouton.

## L’accessibilité dans l’application

- **Le clavier d’abord.** Depuis le 27 novembre, Tab et Shift+Tab passent d’un bouton, d’un onglet, d’une carte d’hôte ou d’une ligne de menu à l’autre, avec un anneau de focus visible, et Entrée ou Espace activent le contrôle qui a le focus ([32aad5e](https://github.com/smodugno/MyTerm/commit/32aad5e)). Les champs de texte n’affichent l’anneau que si le focus est arrivé par le clavier, si bien qu’un clic n’en laisse pas.
- **Le contraste est testé.** Chaque thème est vérifié par un test : 4,5:1 pour le texte, 7:1 en High contrast, et 3:1 pour les bordures des contrôles ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Depuis le 28 novembre, le test couvre aussi les lignes survolées et sélectionnées ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)).
- **Une taille plancher.** Le texte de 10 px a disparu : les étiquettes et les touches font au moins 11 px (12 px sous Windows), et les indications et légendes 12 px ([ea245c4](https://github.com/smodugno/MyTerm/commit/ea245c4)).
- **Des mots, pas seulement de la couleur.** PROD, Telnet « not encrypted », LOG FAILED et « Connect to PROD » sont écrits en toutes lettres, sans dépendre du rouge et du vert.

## Pas encore fait

Au 28 novembre 2026, la prise en charge des lecteurs d’écran pour la sortie du terminal est **prévue** (TERM-013 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) et n’a pas été testée avec VoiceOver, NVDA ou Orca. Le mouvement réduit et les couleurs d’accent restent ouverts. Si vous utilisez des technologies d’assistance, nous dire ce qui ne marche pas est l’une des contributions les plus utiles.
