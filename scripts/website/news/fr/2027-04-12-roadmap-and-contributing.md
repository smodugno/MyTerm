---
title: Où en est MyTerm, et comment aider
slug: roadmap-and-contributing
publish: 2027-04-12
summary: Le dernier article de la première série : ce que dit le suivi des fonctions, la feuille de route vers la 1.0 et les contributions les plus utiles.
source: fd4c57dcd3d4
---

Ceci est le vingtième article hebdomadaire. La série a commencé avec la page Hosts et a passé en revue SSH, les fichiers, les tunnels, les consoles, la journalisation et les releases. Chaque article décrivait ce qui existait le 28 novembre 2026, avec les commits correspondants. Celui-ci prend du recul.

## Compter honnêtement

MyTerm suit chaque fonction prévue dans un seul fichier lisible par une machine, [docs/features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml), qui alimente aussi les tableaux de fonctions de ce site. Le 28 novembre 2026, il listait 200 fonctions :

- 53 partielles : elles fonctionnent, mais tous les critères d’acceptation ne sont pas remplis ou vérifiés ;
- 1 en cours ;
- 146 prévues ;
- **aucune encore marquée implémentée ou vérifiée.**

Cette dernière ligne est voulue. Dans ce fichier, `implemented` signifie que la fonction remplit ses critères d’acceptation, et `verified` exige en plus des tests réussis sur chaque plateforme concernée ([ENGINEERING_RULES.md](https://github.com/smodugno/MyTerm/blob/main/docs/ENGINEERING_RULES.md)). L’essentiel de ce que ces articles ont montré est réel et utilisable, et pourtant partiel selon ce critère. Aucun pourcentage de progression n’est publié au-delà de ces chiffres.

## La route vers la 1.0

La [feuille de route](https://github.com/smodugno/MyTerm/blob/main/ROADMAP.md) donne le périmètre de la 1.0 en une ligne. Elle couvre un terminal GPU rapide et les shells locaux, SSH avec hôtes de rebond, agent et MFA, la sécurité de l’identité des hôtes, et SFTP avec des transferts vérifiés. Puis les tunnels, les consoles série, 10 000 sessions avec import depuis MobaXterm, PuTTY et OpenSSH, les espaces de travail, la journalisation, la coloration, la palette de commandes et des vérifications de mises à jour signées, sur macOS, Windows et Linux. Telnet et mosh viennent ensuite, puis RDP intégré, VNC, X11 et FTP/FTPS dans l’application, et plus tard la boîte à outils réseau et des fonctions entreprise comme un fichier de règles et une CLI d’automatisation. La feuille de route ne promet aucune date, et chaque étape est gratuite.

Les manques nommés dans les articles précédents, comme les divisions imbriquées, les fichiers de règles pour la coloration de la sortie, la connexion via les gestionnaires de mots de passe, la session FTP dans l’application, la journalisation des shells Windows et la signature du code, relèvent tous de ces jalons.

## Comment aider

MyTerm est sous Apache-2.0 et reste gratuit : pas d’édition payante, pas de comptes, pas de télémétrie. Le [guide de contribution](https://github.com/smodugno/MyTerm/blob/main/CONTRIBUTING.md) dit ce qui aide le plus à ce stade :

1. **Les rapports de bugs et les vrais usages.** Votre façon réelle de travailler avec 50 onglets et des milliers d’hôtes vaut plus qu’un souhait de fonction. Utilisez les [GitHub Issues](https://github.com/smodugno/MyTerm/issues) ou les [Discussions](https://github.com/smodugno/MyTerm/discussions).
2. **Les tests sous Windows et Linux.** La plupart des lignes « non vérifié » de ces articles concernent ces deux systèmes. Un essai d’une préversion sur une machine vierge, avec un compte rendu, comble de vrais manques.
3. **La lecture des documents de conception** dans `docs/`, en signalant ce qui est faux.
4. **Du code**, signé selon le [Developer Certificate of Origin](https://developercertificate.org/), dans une pull request au format conventional commits avec la CI au vert sur les trois systèmes.

Deux règles comptent dans chaque contribution. N’incluez jamais de vrais noms d’hôtes, adresses, identifiants ou sorties de clients : utilisez des données fictives, comme chaque capture d’écran de ces articles. Et n’affirmez pas un résultat de test, de plateforme ou de benchmark que vous n’avez pas obtenu vous-même. Pour compiler MyTerm vous-même, voyez le [guide de compilation](https://github.com/smodugno/MyTerm/blob/main/docs/BUILD_GUIDE.md). Les problèmes de sécurité passent par la [politique de sécurité](https://github.com/smodugno/MyTerm/blob/main/SECURITY.md), pas par un ticket public.

Merci de votre lecture. Les actualités continuent dans le [flux Atom](/news.xml), et le journal de développement complet se trouve sur la [page des actualités](/news).
