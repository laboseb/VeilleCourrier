# VeilleCourrier — aide

VeilleCourrier surveille vos boîtes aux lettres (Gmail, Infomaniak, Orange, Outlook.com, Exchange, Yahoo…) et vous signale discrètement chaque nouveau courrier : un point de la couleur du compte et le nom de l'expéditeur s'affichent quelques secondes près de l'horloge. Le contenu des messages n'est jamais téléchargé : pour le lire, ouvrez votre messagerie habituelle.

## 1. Premiers pas

- Installez VeilleCourrier avec son programme d'installation (aucun droit administrateur nécessaire).
- Au premier lancement, la fenêtre des réglages s'ouvre : ajoutez un ou plusieurs comptes, puis cliquez sur **Enregistrer**.
- L'icône enveloppe apparaît dans la zone de notification (près de l'horloge). Si Windows la masque, faites-la glisser depuis la flèche « ^ » vers la barre des tâches pour la garder visible.
- Par défaut, VeilleCourrier démarre avec Windows (onglet **Général**).

## 2. L'alerte

L'alerte montre un bloc par compte, le compte qui a reçu le message le plus récent en haut. Un **trait horizontal** sépare les comptes. Chaque bloc montre :

- un **point de couleur** (la couleur choisie pour le compte), avec sa lettre à l'intérieur pour que l'on distingue les comptes sans dépendre des couleurs ;
- le **nom du compte**, puis l'**expéditeur du dernier message** et son **heure** d'arrivée ;
- en dessous, en plus petit, **jusqu'à 5 messages non lus précédents** de ce compte, du plus récent au plus ancien, avec leur heure, puis « + N autres messages non lus » s'il y en a davantage.

Le nombre de messages précédents (0 à 5) et le nombre de comptes affichés se règlent dans l'onglet **Affichage**.

Actions possibles :

- **Cliquer sur un compte** ouvre sa messagerie et retire son bloc : le webmail, le programme indiqué dans le compte (par exemple Outlook) ou, si rien n'est indiqué, le **logiciel de messagerie par défaut de Windows** (Thunderbird, Outlook…).
- **Épingler** garde l'alerte affichée jusqu'à sa fermeture.
- **✕** ferme l'alerte.
- Tant que la souris survole l'alerte, le compte à rebours est suspendu.
- **Message lu ailleurs** : dès qu'un message signalé est lu (ou supprimé, déplacé), quelle que soit la façon de le lire (webmail, logiciel comme Outlook ou Thunderbird, téléphone), il disparaît de l'alerte, du volet latéral, des dernières alertes et du point de l'icône. S'il reste d'autres messages non lus, le plus récent passe en tête. Dans l'heure qui suit une alerte, et tant qu'il reste des messages signalés non lus, VeilleCourrier relit leur état **au moins toutes les 30 secondes**, même si le serveur ne prévient pas d'une lecture faite ailleurs ; ensuite, au rythme normal du compte. En mode immédiat (IDLE), c'est souvent instantané. Un message déjà lu avant d'être détecté ne déclenche aucune alerte.
- Un **rond creux** signale un compte en erreur (connexion perdue, identification refusée). Ce signalement est limité à une fois par heure et par compte.

L'alerte ne prend jamais le focus : elle n'interrompt pas la saisie en cours.

### Trois styles d'alerte (onglet Affichage)

- **Carte dans un coin de l'écran** : la carte apparaît dans le coin choisi et disparaît seule après la durée réglée.
- **Fenêtre flottante** : faites glisser la carte par son en-tête doré ; sa position est mémorisée pour les alertes suivantes. Le bouton **Réinitialiser la position** la ramène dans le coin choisi.
- **Volet latéral discret** : un fin **liseré bleu nuit et or** reste au bord droit ou gauche de l'écran. Pour chaque compte ayant du nouveau, une **marque de sa couleur** apparaît sur le liseré, sans rien masquer. Poussez la souris contre le bord : après le **délai d'ouverture** (500 ms par défaut, réglable de 0 à 3 s), le volet s'ouvre et montre les nouveaux messages, ou les derniers reçus. Il se replie dès que la souris s'éloigne. Un simple passage de la souris ne l'ouvre pas. En option, le volet peut aussi s'ouvrir quelques secondes à l'arrivée d'un courrier. Le liseré se masque pendant un plein écran ou une présentation.

### Taille et thème

- **Taille du contenu (zoom)** : de 80 % à 250 %. Textes, points et boutons de l'alerte grandissent ensemble, pour un meilleur confort de lecture (personnes âgées, écrans éloignés).
- **Thème** : « Bleu nuit et or », « Ivoire et bleu nuit » ou « Comme Windows ». Il s'applique à l'alerte et à la fenêtre des réglages, immédiatement.
- Le bouton **Aperçu de l'alerte** montre le résultat avec les réglages affichés, même avant de les enregistrer.

## 3. Le menu de l'icône

Clic gauche sur l'icône : affiche les derniers messages signalés. Clic droit :

- **Afficher les dernières alertes** : les 50 derniers messages, conservés en mémoire seulement.
- **Vérifier maintenant** : contrôle immédiat de tous les comptes.
- **Annonce vocale** : active ou coupe la voix d'un clic.
- **Pause** : 1 heure, ou jusqu'à demain 7 h. Pendant une pause, rien ne s'affiche ni ne sonne, mais l'icône change quand même de couleur.
- **Réglages…**, **Aide**, **Rechercher une mise à jour** et **Quitter**.

## 4. Ajouter un compte

Dans l'onglet **Comptes**, cliquez sur **Ajouter un compte** et choisissez le fournisseur : le serveur, le port, l'adresse du webmail et une couleur sont préremplis.

- **Nom** : affiché dans l'alerte (« Gmail perso », « Messagerie pro »…).
- **Identifiant** : en général l'adresse mail complète.
- **Mot de passe** : un mot de passe d'application (voir chapitre 5). Il est chiffré dès sa saisie et n'est plus jamais affiché.
- **Couleur** et **lettre** du point.
- **Surveillance** : *immédiate (IDLE)* si le serveur le permet (recommandé), sinon *relève* toutes les N secondes.
- **Dossiers** : INBOX par défaut ; vous pouvez en ajouter (jusqu'à 5, séparés par des virgules).
- **Ouvrir au clic** : adresse du webmail ou programme (par exemple `outlook.exe`). Laissé vide, c'est le logiciel de messagerie déclaré par défaut dans Windows qui s'ouvre (Paramètres > Applications > Applications par défaut).
- **Annonce vocale** : nom prononcé (« Gmail », « la messagerie du bureau »…).
- **Importants / Ignorer** : un motif par ligne. `@exemple.fr` désigne un domaine, `nom@exemple.fr` une adresse, tout autre texte un fragment du nom ou de l'adresse. Cochez **Signaler seulement les expéditeurs importants** pour ne voir qu'eux.

Le bouton **Tester** vérifie la connexion, l'identification et les dossiers sans rien modifier.

## 5. Les mots de passe d'application (indispensables)

La plupart des fournisseurs refusent désormais votre mot de passe habituel dans un logiciel autre que le leur. Ils demandent un **mot de passe d'application** : un mot de passe dédié à un seul logiciel, que l'on peut supprimer à tout moment sans changer son mot de passe principal. C'est plus sûr : VeilleCourrier ne connaît jamais votre vrai mot de passe et ne peut rien faire de plus que lire la liste des nouveaux messages.

### Gmail

- Activez la **validation en deux étapes** : Compte Google > Sécurité > Validation en deux étapes.
- Ouvrez ensuite directement la page `myaccount.google.com/apppasswords` (le lien n'apparaît plus toujours dans les menus).
- Donnez un nom (« VeilleCourrier ») et copiez le code de 16 lettres affiché.
- Dans VeilleCourrier : serveur `imap.gmail.com`, port 993, identifiant = adresse Gmail complète, mot de passe = ce code (les espaces sont acceptés).
- Vérifiez dans Gmail (Paramètres > Transfert et POP/IMAP) que l'accès IMAP est activé.

> Comptes **Google Workspace** (adresses professionnelles hébergées par Google) : Google n'accepte plus aucun mot de passe d'application depuis mai 2025. Utilisez OAuth2 (chapitre 6).

> Le mot de passe d'application est révoqué par Google si vous changez le mot de passe de votre compte : il faut alors en créer un nouveau.

### Infomaniak

- Le mot de passe à utiliser est celui **créé pour l'adresse mail** dans le Manager Infomaniak (Service Mail > l'adresse > Mots de passe), ou depuis l'application Mail Infomaniak. Ce n'est **pas** le mot de passe de votre compte Infomaniak.
- Si la validation en deux étapes est activée sur votre compte, utilisez un mot de passe d'application généré dans le Manager.
- Ce mot de passe n'est affiché qu'une fois : saisissez-le aussitôt dans VeilleCourrier.
- Serveur `mail.infomaniak.com`, port 993, identifiant = adresse complète.

### Orange

- Connectez-vous à l'Espace client Orange > **Infos personnelles > Connexion et sécurité > Mot de passe pour logiciels et applications de messagerie tiers**, puis générez-le.
- Vérifiez dans les paramètres de sécurité du webmail que l'accès **POP/IMAP est autorisé**.
- Serveur `imap.orange.fr`, port 993, identifiant = adresse Orange complète.
- Une fois ce mot de passe généré, il est le seul accepté par les logiciels de messagerie : mettez-le aussi à jour dans vos autres logiciels (Thunderbird…).

### Yahoo, iCloud et autres

- **Yahoo** : Sécurité du compte > Générer un mot de passe d'application. Serveur `imap.mail.yahoo.com`.
- **iCloud** : account.apple.com > Connexion et sécurité > Mots de passe pour app. Serveur `imap.mail.me.com`.
- **Free, SFR, La Poste** : l'accès IMAP doit être activé dans l'espace abonné ; utilisez le mot de passe de la messagerie.
- **Nordnet** : serveur `imap.nordnet.fr`, port 993 ; identifiant = partie avant `@nordnet.fr`, mot de passe de la boîte de messagerie.

## 6. OAuth2 (connexion par le navigateur)

Avec OAuth2, vous vous connectez dans votre navigateur, chez le fournisseur ; VeilleCourrier reçoit un jeton limité à la messagerie, sans jamais voir votre mot de passe. OAuth2 est **obligatoire pour Outlook.com / Hotmail / Live** (Microsoft refuse tout mot de passe en IMAP depuis septembre 2024) et pour **Google Workspace**. Il est facultatif pour Gmail personnel.

OAuth2 demande d'inscrire une fois une « application » chez le fournisseur, pour obtenir un **identifiant d'application (client ID)**.

### Outlook.com / Hotmail (Microsoft)

- Rendez-vous sur `entra.microsoft.com` (ou le portail Azure) > **Inscriptions d'applications > Nouvelle inscription**. Un compte Azure gratuit peut être demandé si vous n'avez pas encore d'annuaire Microsoft Entra.
- Nom : VeilleCourrier. Types de comptes : **Comptes Microsoft personnels uniquement** (ou « tout annuaire et comptes personnels »).
- URI de redirection : plateforme **Client public/natif (mobile et bureau)**, valeur `http://localhost`.
- Dans **Authentification**, réglez « Autoriser les flux de clients publics » sur **Oui**.
- Dans **Autorisations d'API**, ajoutez la permission déléguée **IMAP.AccessAsUser.All** (Microsoft Graph) et `offline_access`.
- Copiez l'**ID d'application (client)**.
- Dans VeilleCourrier : fournisseur Outlook.com, identification OAuth2 Microsoft, collez l'ID ; locataire `consumers` pour un compte personnel (`organizations` ou l'ID de l'annuaire pour un compte professionnel Microsoft 365).
- Cliquez sur **Se connecter dans le navigateur…**, acceptez l'accès : c'est terminé.

### Google (Gmail, Google Workspace)

- Sur `console.cloud.google.com`, créez un projet.
- **API et services > Écran de consentement OAuth** : type *Externe* (ou *Interne* pour Workspace), ajoutez votre adresse comme utilisateur test.
- **Identifiants > Créer des identifiants > ID client OAuth**, type **Application de bureau**.
- Copiez l'**ID client** et le **code secret du client** dans VeilleCourrier (le code secret est chiffré comme un mot de passe).
- Cliquez sur **Se connecter dans le navigateur…**.

> Projet Google en mode « test » : Google invalide les jetons au bout de 7 jours, il faut alors se reconnecter. Pour un compte Gmail personnel, le mot de passe d'application reste donc plus pratique. Pour Workspace, une application de type *Interne* n'a pas cette limite.

## 7. Exchange sur site (EWS)

- Choisissez **Exchange sur site (EWS)** et indiquez l'URL du service, par exemple `https://msg.exemple.fr/EWS/Exchange.asmx`.
- Identification **Session Windows** (recommandée) : Kerberos ou NTLM avec votre session ; aucun mot de passe n'est stocké. Sinon, **Mot de passe** avec `DOMAINE\compte` ou l'adresse.
- Seule la **boîte de réception** est surveillée, par relève (60 s par défaut, 30 s minimum).
- Les expéditeurs internes s'affichent par leur nom (l'adresse interne Exchange n'est pas montrée).

## 8. Tuta

Tuta (ex-Tutanota) chiffre les messages de bout en bout et ne propose **ni IMAP, ni API** : aucun logiciel tiers ne peut s'y connecter, VeilleCourrier compris. Une solution existe seulement avec une offre **Business** utilisant un **domaine personnalisé** : le support Tuta peut activer le **transfert automatique** vers une autre adresse. Ajoutez alors cette autre boîte dans VeilleCourrier avec ses propres réglages IMAP, en la nommant « Tuta » et en lui donnant la couleur de votre choix. Attention : les messages transférés ne sont plus chiffrés de bout en bout.

## 9. Confidentialité et sécurité

- **Ce qui est lu** : uniquement l'en-tête « De » (expéditeur) des nouveaux messages. Ni objet, ni contenu, ni pièce jointe ne sont demandés au serveur.
- **Rien n'est modifié** : les boîtes sont ouvertes en lecture seule, aucun message n'est marqué comme lu.
- **Connexions** : TLS obligatoire et certificat toujours vérifié (magasin Windows + autorités publiques). Les connexions non chiffrées sont refusées.
- **Secrets** : mots de passe et jetons chiffrés par **DPAPI**, liés à votre session Windows sur ce poste (même protection que le Gestionnaire d'identification). Ils ne sont jamais affichés, ni écrits dans la configuration ou le journal.
- **Historique** : en mémoire seulement, effacé à la fermeture.
- **Journal** : états de connexion et erreurs, jamais d'expéditeur.
- **Mode d'affichage de l'expéditeur** (onglet Confidentialité) : nom et adresse, nom seul, initiales ou « Nouveau message ». Pratique en salle partagée ou pendant un partage d'écran.
- **Bouton « Supprimer tous les secrets »** : efface tous les mots de passe et jetons enregistrés.
- Aucune télémétrie : VeilleCourrier ne contacte que les serveurs de messagerie que vous avez déclarés et, pour les mises à jour (désactivables, voir section 14), le site GitHub du projet. Aucune donnée vous concernant n'est envoyée à GitHub.

### Comment vos mots de passe sont protégés

Le **type d'identifiant** (mot de passe de messagerie, mot de passe d'application, connexion OAuth2) est **imposé par votre fournisseur**, pas par VeilleCourrier : la section 5 indique ce que demande chacun. Ce dont VeilleCourrier est responsable, c'est de la façon dont il **conserve** et **utilise** cet identifiant :

- **Où ils sont rangés** : un petit fichier chiffré par compte, dans `%APPDATA%\VeilleCourrier\secrets\`. Le fichier de configuration (`config.toml`) n'en contient aucun, l'export non plus.
- **Comment ils sont chiffrés** : par **DPAPI**, le coffre intégré à Windows (le même que celui du Gestionnaire d'identification, d'Edge ou de Chrome). Windows chiffre chaque secret en **AES-256**, avec un contrôle d'intégrité **HMAC-SHA-512**, à l'aide d'une clé maîtresse elle-même protégée par **votre mot de passe de session Windows**. VeilleCourrier ne voit ni ne stocke jamais cette clé.
- **Conséquence** : le fichier est illisible pour un autre utilisateur du PC, et inutilisable s'il est copié sur un autre ordinateur ou sur une clé USB.
- **Quand ils sont utilisés** : le mot de passe est déchiffré en mémoire juste avant la connexion, envoyé **uniquement** au serveur du compte, **à l'intérieur de la connexion TLS** chiffrée, puis effacé de la mémoire. Il n'apparaît jamais à l'écran (le champ reste vide après enregistrement), ni dans le journal, ni dans les messages d'erreur.
- **Avec OAuth2** (imposé notamment par Outlook.com) : VeilleCourrier ne connaît jamais votre mot de passe ; il garde seulement un jeton, chiffré de la même façon, que vous pouvez révoquer à tout moment chez le fournisseur. Avec Exchange et la session Windows, rien n'est stocké du tout.
- **Les limites, honnêtement** : comme pour tous les logiciels qui retiennent un mot de passe, un programme malveillant qui tournerait **dans votre propre session Windows** pourrait demander à Windows de le déchiffrer. Ce qui dépend de vous : verrouiller votre session quand vous vous absentez (Windows + L) et garder un antivirus à jour. Si votre fournisseur impose un mot de passe d'application, c'est plutôt un avantage : il ne donne pas accès à votre compte principal et se révoque chez le fournisseur sans changer votre mot de passe habituel.
- **Effacer** : le bouton **Supprimer tous les secrets enregistrés** (onglet Confidentialité) les efface d'un coup ; la désinstallation propose aussi de les effacer. Si un administrateur réinitialise votre mot de passe Windows (sans que vous le changiez vous-même), Windows ne peut plus les déchiffrer : il suffit de les saisir à nouveau.

## 10. Silence

- **Plein écran et présentations** : aucune alerte quand une application occupe tout l'écran ou que Windows est en mode présentation (option activée par défaut).
- **Plage horaire** : par exemple de 20:00 à 07:30 (la plage peut passer minuit).
- **Pause** depuis le menu de l'icône.
- Windows ne permet pas de détecter de façon fiable un partage d'écran Teams ou Zoom : utilisez la **Pause**, ou le mode d'affichage « Initiales » ou « Masqué ».

Pendant un silence, les messages restent dans l'historique et la couleur de l'icône change.

## 11. Son et annonce vocale

- **Carillon** : le son « Notification » de Windows.
- **Annonce vocale** : « Vous avez un nouveau courrier sur Gmail ». La voix utilise la langue de l'interface (français ou anglais) si une voix correspondante est installée dans Windows (Paramètres > Heure et langue > Voix).
- Chaque compte peut avoir son annonce activée ou non, et son propre nom prononcé.
- L'expéditeur n'est jamais prononcé.

## 12. Réseau et proxy

- **Direct** : connexion sans proxy.
- **Proxy système** : celui des paramètres Internet de Windows. Pour l'IMAP, seul un proxy fixe (`hôte:port`) est utilisable ; un script PAC n'est pris en compte que pour EWS et OAuth2.
- **Manuel** : proxy HTTP acceptant la méthode CONNECT vers le port 993. Un proxy exigeant une authentification n'est pas pris en charge pour l'IMAP.

## 13. Exporter et importer

L'onglet **Général** permet d'exporter la configuration (sans aucun secret) dans un fichier `.toml`, puis de l'importer sur un autre poste. Après un import, saisissez à nouveau les mots de passe ou refaites la connexion OAuth2 : les secrets DPAPI ne sont pas transférables, par conception.

## 14. Mises à jour

Dans l'onglet **Général**, VeilleCourrier recherche les nouvelles versions sur GitHub au démarrage puis toutes les 6 heures. Par défaut, une nouvelle version est **installée automatiquement** : elle est téléchargée, son empreinte SHA-256 est comparée à celle publiée par GitHub, puis elle s'installe et VeilleCourrier redémarre seul, en quelques secondes. Vos comptes et mots de passe sont conservés.

- Décochez **Les installer automatiquement** pour qu'une fenêtre vous propose chaque nouvelle version.
- L'onglet Général affiche la **version installée**. **Rechercher maintenant** interroge GitHub et affiche la réponse juste en dessous : « Vous avez la dernière version », ou « La version X est disponible » avec un bouton **Installer** (l'installation se fait dès que vous fermez la fenêtre des réglages).
- **Voir toutes les versions sur GitHub** ouvre la page des versions dans votre navigateur (notes de chaque version, fichiers à télécharger).
- Dans le menu de l'icône, **Rechercher une mise à jour** fait la même vérification ; sa réponse s'affiche au premier plan.
- Seules les Releases officielles du projet sont acceptées ; un fichier qui ne correspond pas à l'empreinte publiée n'est jamais lancé.

## 15. Dépannage

- **« identification refusée »** : mot de passe d'application erroné, révoqué ou absent ; accès IMAP désactivé chez le fournisseur. Après un refus, VeilleCourrier attend 15 minutes avant de réessayer (puis 30 min, puis 1 h) pour ne pas faire verrouiller votre compte. « Vérifier maintenant » force un nouvel essai.
- **« jeton OAuth2 refusé » / « reconnectez le compte »** : refaites **Se connecter dans le navigateur…**.
- **« négociation TLS… certificat vérifié »** : le certificat du serveur n'est pas reconnu (serveur interne avec certificat auto-signé, inspection TLS du proxy). Installez l'autorité de certification dans le magasin Windows.
- **« délai de connexion dépassé »** : réseau ou pare-feu ; le port 993 sortant doit être ouvert vers le serveur IMAP.
- **« le proxy exige une authentification (407) »** : demandez un contournement pour le serveur IMAP, ou utilisez le mode direct.
- **EWS « accès refusé (HTTP 401) »** : vérifiez l'URL et le mode d'identification ; avec la session Windows, le poste doit être dans le domaine.
- **Pas d'alerte alors que des messages arrivent** : vérifiez la pause, la plage de silence, le mode plein écran et les listes « Ignorer » / « importants seulement ».
- Le **journal** (bouton dans l'onglet Général) donne le détail des erreurs.

## 16. Fichiers

- Configuration : `%APPDATA%\VeilleCourrier\config.toml` (aucun secret).
- Secrets chiffrés : `%APPDATA%\VeilleCourrier\secrets\`.
- Journal : `%LOCALAPPDATA%\VeilleCourrier\journal.log` (1 Mo maximum).
- Démarrage automatique : valeur « VeilleCourrier » dans `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

La désinstallation retire le programme et le démarrage automatique ; vos réglages sont conservés, sauf si vous les supprimez.
