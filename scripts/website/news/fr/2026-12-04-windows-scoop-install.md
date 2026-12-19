---
title: Installer MyTerm sous Windows avec Scoop
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: MyTerm a son propre bucket Scoop : deux commandes installent la version candidate sous Windows, le téléchargement est vérifié et vos données sont conservées.
source: e53cd93dee50
---

Depuis le 4 décembre 2026, MyTerm a son propre bucket [Scoop](https://scoop.sh/), [smodugno/scoop-bucket](https://github.com/smodugno/scoop-bucket). Si vous utilisez déjà Scoop sous Windows, deux commandes dans PowerShell installent la version candidate actuelle :

```
scoop bucket add MyTerm https://github.com/smodugno/scoop-bucket
scoop install MyTerm/MyTerm-rc
```

## Ajouté

- **Le paquet `MyTerm-rc`.** C’est le `.zip` portable des [GitHub Releases](https://github.com/smodugno/MyTerm/releases), décompressé par Scoop, avec un raccourci dans le menu Démarrer. Aucun droit d’administrateur n’est nécessaire. Les versions candidates ne sont pas encore signées.
- **Un téléchargement vérifié.** Scoop compare le fichier au SHA-256 publié avec la version et le refuse s’ils diffèrent.
- **Des données qui survivent aux mises à jour.** Les réglages, les sessions, les journaux et les hôtes SSH de confiance se trouvent dans le dossier persist de Scoop, `~\scoop\persist\MyTerm-rc\data` ; ils sont donc conservés lors des mises à jour et des réinstallations. `scoop uninstall --purge MyTerm-rc` les supprime aussi. Les mots de passe enregistrés restent, comme toujours, dans le Gestionnaire d’identification de Windows.
- **Les nouvelles versions arrivent seules.** Le bucket interroge GitHub Releases toutes les quatre heures et reprend chaque nouvelle version candidate sans intervention.
- **MyTerm sait qu’il vient de Scoop.** À partir de la prochaine version candidate, une copie installée ainsi ne remplace plus ses propres fichiers quand sa vérification des mises à jour trouve une nouvelle version. La page Updates affiche à la place la commande : `scoop update MyTerm-rc`. La version que Scoop a enregistrée reste ainsi exacte. D’ici là, avec 0.1.0-rc.5, mettez à jour avec cette commande et non depuis l’application.

Les détails figurent sur la [page de téléchargement pour Windows](/download-windows) et dans [Où MyTerm conserve vos données](https://github.com/smodugno/MyTerm/blob/main/docs/user/DATA_LOCATIONS.md) (en anglais).

## Corrigé

Rien dans ce billet.

## Non testé

- L’installation réussit sur un runner `windows-latest` de GitHub Actions, dans les [contrôles](https://github.com/smodugno/scoop-bucket/actions) du bucket. Personne ne l’a encore essayée à la main sur un poste Windows 10 ou 11.
- La façon dont MyTerm reconnaît une installation Scoop est couverte par des tests automatiques de l’arborescence des dossiers, pas encore par une exécution dans une véritable installation Scoop.

Si vous l’essayez, dites-nous comment cela s’est passé dans les [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
