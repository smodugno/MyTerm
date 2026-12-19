---
title: MyTerm arrive sur le Microsoft Store, et RC5 rencontre Windows 11
slug: store-submission-and-windows-11
publish: 2026-12-04
kind: announcement
summary: MyTerm 0.1.0-rc.5 est soumis au Microsoft Store et attend sa validation. Nous avons aussi testé RC5 à la main sous Windows 11 : bilan et correctifs.
source: debced16e6dc
---

Le 4 décembre 2026, nous avons soumis [MyTerm 0.1.0-rc.5](/news/release-candidate-5) au Microsoft Store. L’examen par Microsoft (certification) prend en général un à trois jours ouvrés ; nous en reparlerons quand la fiche sera en ligne. D’ici là, utilisez le `.msi` ou le `.zip` portable de la [page de téléchargement](/download).

## Pourquoi une version Store

- **Plus d’avertissement SmartScreen.** Nos fichiers Windows ne sont pas encore signés, donc Windows avertit au sujet du `.msi` ; Microsoft signe les paquets du Store à la livraison.
- **Mises à jour par Windows.** Windows installe et met à jour MyTerm comme toute application du Store ; MyTerm n’y cherche pas lui-même les mises à jour. Comme toute version de MyTerm, elle est gratuite et ne demande aucun compte.
- **La même application.** Compilée par la même CI depuis le même commit que la version GitHub.

Les captures de la fiche viennent de la vraie version Windows, avec des hôtes inventés et des adresses de documentation :

![La page Hosts sous Windows](/assets/news/store-windows/hosts.png)
![Deux volets PowerShell côte à côte](/assets/news/store-windows/split.png)
![La palette de commandes](/assets/news/store-windows/palette.png)
![Le thème Light](/assets/news/store-windows/light.png)

## RC5 sous Windows 11, testée à la main

RC5 a passé deux séries de tests manuels sur notre nouvelle machine sous Windows 11 Enterprise 24H2.

### Ce qui fonctionne

- **Installation.** Le `.msi` téléchargé dans Edge correspond à `SHA256SUMS`. Edge et SmartScreen préviennent que le fichier « isn't commonly downloaded » (rarement téléchargé) et que l’éditeur est inconnu, normal sans signature ; Smart App Control ne l’a pas bloqué. **About** affiche 0.1.0-rc.5.
- **Shells locaux.** PowerShell et cmd dans des onglets, couleurs, recherche dans l’historique de défilement, Ctrl+Shift+C / Ctrl+Shift+V. Le collage par clic droit fonctionne une fois activé (**Settings › Terminal › Paste with the mouse** ; désactivé par défaut).
- **Onglets et volets.** Renommer, dupliquer, réordonner, diviser, **Close other tabs**, Ctrl+Shift+T et la palette de commandes avec Ctrl+Shift+P.
- **SSH, SFTP et tunnels.** Connexion par clé, vérification de la clé d’hôte à la première connexion (sans question ensuite), téléchargement, envoi avec les choix « le fichier existe déjà », redirection de port locale et proxy SOCKS.
- **Presse-papiers via le Bureau à distance.** Le texte en cyrillique passe intact dans les deux sens entre Mac et Windows.
- **Thèmes.** Dark, Light et High contrast ; agrandir, restaurer et les dispositions d’ancrage de Windows 11 (Win+Z).
- **Export.** Sortie du terminal enregistrée en texte et en HTML.
- **Mémoire.** MyTerm lui-même utilisait environ 15 Mo sans onglet et 149 Mo avec 30 onglets PowerShell, à 0 % de CPU au repos ; la fenêtre de fermeture a compté les 30 sessions.
- **Désinstallation.** **Settings › Apps** supprime le programme et garde vos sessions enregistrées.

Le client RDP intégré s’est aussi connecté pour la première fois à Windows 11 avec l’authentification au niveau du réseau (NLA).

### Trouvé et en cours de correction pour RC6

- **Carte de connexion RDP :** Tab ne passait pas du nom d’utilisateur au mot de passe ; quand un serveur exige NLA et qu’aucun mot de passe n’était saisi, les champs disparaissaient ; un identifiant enregistré pouvait s’appeler « RDP RDP … ». Corrigé ([#138](https://github.com/smodugno/MyTerm/pull/138)).
- **SSH :** si le fichier de clé d’une session n’existe pas, MyTerm demande un mot de passe sans prévenir au lieu de signaler que le fichier manque.
- **Panneau Fichiers :** en renommant un fichier, Ctrl+A ne sélectionne pas l’ancien nom, et le nouveau s’y ajoute.
- **Barre de titre :** sous Windows, elle suit le mode clair ou sombre de Windows, pas le thème de MyTerm.

### Pas encore testé

- La mise à jour depuis l’application sous Windows et le premier démarrage avec un profil vide : en cours.
- La mise à l’échelle à 125 % et 150 % : impossible à changer via le Bureau à distance.
- Le Narrateur au-delà des bases, et 60 onglets (la machine de test a 4 Go de mémoire).
- Le transfert X11 et le Bureau à distance vers un autre ordinateur depuis Windows.

Un problème ? Dites-le-nous dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
