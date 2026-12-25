import sys, base64, html
lang = sys.argv[1]  # fr / en
T = (lambda fr, en: fr) if lang == 'fr' else (lambda fr, en: en)
ICON = base64.b64encode(open('/home/user/veillecourrier/assets/veillecourrier.png','rb').read()).decode()
CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{background:transparent;font-family:'Open Sans',sans-serif;-webkit-font-smoothing:antialiased}
.scene{padding:28px;display:inline-block}
.bureau{background:linear-gradient(135deg,#3b5b8c,#6a87b3 60%,#9db3d1);border-radius:10px;padding:40px 30px 30px 260px;position:relative}
.alerte{width:380px;border:1px solid var(--bord);background:var(--fond);box-shadow:0 10px 28px rgba(0,0,0,.35);position:relative}
.alerte .filet{height:2px;background:var(--filet)}
.alerte .tete{height:28px;display:flex;align-items:center;padding:0 8px 0 14px}
.alerte .titre{flex:1;font-size:11px;font-weight:600;color:var(--compte);letter-spacing:.2px}
.alerte .btn{width:26px;height:26px;display:flex;align-items:center;justify-content:center;color:var(--doux);font-size:13px}
.alerte .btn.on{color:var(--filet)}
.alerte .sep{height:1px;background:var(--bord);margin:0 14px 2px}
.ligne{height:32px;display:flex;align-items:center;padding:0 14px;margin:0 4px}
.ligne.survol{background:var(--survol)}
.pt{width:20px;height:20px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:10px;font-weight:700;border:1.8px solid #F7D08A;flex:none}
.pt.creux{background:transparent!important;border:3px solid}
.compte{width:104px;margin-left:10px;font-size:12px;font-weight:600;color:var(--compte);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.exp{flex:1;margin-left:8px;font-size:12px;color:var(--texte);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.exp.err{color:var(--erreur)}
.heure{width:44px;text-align:right;font-size:11px;color:var(--doux)}
.prec{height:20px;display:flex;align-items:center;padding:0 14px 0 156px;margin:0 4px;font-size:10.5px;color:var(--texte);opacity:.85}
.prec .e{flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.prec .h{width:44px;text-align:right;color:var(--doux)}
.prec.reste .e{color:var(--doux);opacity:1}
.bloc{padding-bottom:4px}.bloc.survol{background:var(--survol);margin:0 4px}.bloc.survol .ligne,.bloc.survol .prec{margin:0}
.sepb{height:1px;background:var(--bord);margin:0 14px}
.pied{height:24px;padding:0 14px;display:flex;align-items:center;font-size:11px;color:var(--doux)}
.nuit{--fond:#0B1630;--survol:#1C2F5E;--bord:#2A3F73;--filet:#F2A93B;--compte:#F2A93B;--texte:#EEF1F7;--doux:#A9B4CC;--erreur:#F06B5B}
.ivoire{--fond:#FBF7EE;--survol:#F2EAD8;--bord:#C8913A;--filet:#E8892B;--compte:#A86312;--texte:#0B1630;--doux:#4A5778;--erreur:#B42B1E}
.barre{position:absolute;left:0;right:0;bottom:0;height:44px;background:rgba(20,24,36,.92);border-radius:0 0 10px 10px;display:flex;align-items:center;justify-content:flex-end;padding:0 16px;gap:14px;color:#fff;font-size:12px}
.barre img{width:20px;height:20px}
.menu{position:absolute;background:#2b2b2b;color:#f2f2f2;border:1px solid #444;border-radius:8px;padding:6px 0;font-size:13px;width:290px;box-shadow:0 12px 30px rgba(0,0,0,.45)}
.menu div{padding:6px 18px 6px 34px;position:relative}
.menu .h{background:#3d3d3d}
.menu .chk:before{content:'✓';position:absolute;left:13px}
.menu .gris{color:#8a8a8a}
.menu hr{border:0;border-top:1px solid #4a4a4a;margin:5px 0}
.menu .fl:after{content:'›';position:absolute;right:14px}
/* fenêtre réglages */
.fen{width:1000px;height:720px;background:#0B1630;border:1px solid #2A3F73;box-shadow:0 18px 50px rgba(0,0,0,.45);display:flex;flex-direction:column;color:#EEF1F7;font-size:14.5px;border-radius:8px;overflow:hidden}
.tb{height:32px;background:#202020;display:flex;align-items:center;padding:0 0 0 12px;font-size:12px;color:#ddd;gap:8px}
.tb img{width:16px;height:16px}.tb .sp{flex:1}.tb span.c{width:46px;text-align:center;font-size:13px}
.ent{height:58px;display:flex;align-items:center;padding:0 14px;gap:10px;border-bottom:1px solid #2A3F73}
.ent .nom{font-size:24px;font-weight:600;color:#F2A93B}.ent .v{font-size:12px;color:#A9B4CC}
.ent .sp{flex:1}.sel{padding:3px 9px;border-radius:6px;font-size:14px}.sel.on{background:#8A5E1C;border:1px solid #F7D08A}
.corps{flex:1;display:flex;min-height:0}
.nav{width:178px;border-right:1px solid #2A3F73;padding:10px 9px;display:flex;flex-direction:column;gap:8px}
.nav div{height:34px;border-radius:6px;display:flex;align-items:center;justify-content:center;font-size:15.5px}
.nav .on{background:#F2A93B;color:#0B1630;border:1px solid #F7D08A}
.nav .bas{margin-top:auto;font-size:11.5px;color:#A9B4CC;justify-content:flex-start;height:auto;text-align:left}
.cont{flex:1;padding:14px 20px;overflow:hidden}
.pied2{height:52px;border-top:1px solid #2A3F73;display:flex;align-items:center;padding:0 14px;gap:10px}
.b{padding:5px 12px;border-radius:6px;background:#13224A;border:1px solid #2A3F73;font-size:14.5px;white-space:nowrap}
.b.or{background:#F2A93B;color:#0B1630;font-weight:700;border-color:#F7D08A}
.b.dis{color:#5d6a88}
.t{font-size:18px;color:#F2A93B;font-weight:600;margin:4px 0 4px}
.n{font-size:12.5px;color:#A9B4CC}
.carte{background:#13224A;border:1px solid #2A3F73;border-radius:8px;padding:10px 12px;display:flex;align-items:center;gap:10px;margin:8px 0}
.carte .pt{width:26px;height:26px;font-size:14px;border-width:1.5px}
.carte .nm{font-size:16px;font-weight:700;color:#F7D08A}
.carte .info{flex:1}
.ok{color:#7FD19B;font-size:13px;margin:-2px 0 6px 2px}
.enc{background:#15244C;border:1px solid #8A6A2E;border-radius:8px;padding:10px 12px;color:#F7D08A;font-size:13.5px;margin:6px 0}
.grille{display:grid;grid-template-columns:200px 1fr;gap:10px 14px;align-items:center;margin-top:8px}
.ch{background:#070F22;border:1px solid #2A3F73;border-radius:6px;height:26px;padding:0 8px;display:flex;align-items:center;font-size:14px}
.ch.ph{color:#6f7b98}
.cb{display:inline-flex;align-items:center;gap:6px}.cb:before{content:'✔';display:inline-flex;width:16px;height:16px;background:#13224A;border:1px solid #2A3F73;border-radius:4px;font-size:11px;align-items:center;justify-content:center;color:#F7D08A}
.cb.vide:before{content:''}
.rad{display:inline-flex;align-items:center;gap:6px;margin-right:14px}.rad:before{content:'';width:12px;height:12px;border-radius:50%;border:1px solid #2A3F73;background:#13224A}
.rad.on:before{background:#F2A93B;box-shadow:inset 0 0 0 3px #13224A}
.sw{display:inline-block;width:18px;height:18px;border-radius:50%;margin-right:3px;border:1px solid #2A3F73;vertical-align:middle}
.h1{font-size:26px;color:#F2A93B;font-weight:600}.regle{height:2px;background:#F2A93B;width:600px;margin:2px 0 8px}
.h2{font-size:19px;color:#F2A93B;font-weight:600;margin-top:10px}.h3{font-size:16px;color:#F7D08A;font-weight:600;margin-top:6px}
.p{margin:4px 0;line-height:1.45}.pu{margin:3px 0 3px 8px;display:flex;gap:8px;line-height:1.45}.pu:before{content:'◆';color:#F2A93B;font-size:10px;margin-top:4px}
code{background:#070F22;color:#F7D08A;font-family:'DejaVu Sans Mono',monospace;font-size:13px;padding:0 3px}
b{color:#fff}
"""
def tr_(fr,en): return T(fr,en)
def alerte(theme, lignes, titre='VEILLECOURRIER', pied=None, epingle=False, survol=None):
    h=f'<div class="alerte {theme}"><div class="filet"></div><div class="tete"><div class="titre">{titre}</div><div class="btn {"on" if epingle else ""}"><svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3"><path d="M10 1.5l4.5 4.5-2 .7-2.6 2.6.3 3.2-1.2 1.2-3-3-3.8 3.8M4.2 7.6l1.2-1.2 3.2.3 2.6-2.6.7-2z"/></svg></div><div class="btn">✕</div></div><div class="sep"></div>'
    for i,b in enumerate(lignes):
        coul,let,cpt,exp,hr,err=b[:6]; prec=b[6] if len(b)>6 else []; reste=b[7] if len(b)>7 else 0
        if i: h+='<div class="sepb"></div>'
        txtcol = '#0B1630' if coul in ('#F2A93B','#EF9F27') else '#fff'
        pt = f'<div class="pt creux" style="border-color:{coul}"></div>' if err else f'<div class="pt" style="background:{coul};color:{txtcol}">{let}</div>'
        h+=f'<div class="bloc {"survol" if survol==i else ""}"><div class="ligne">{pt}<div class="compte">{cpt}</div><div class="exp {"err" if err else ""}">{html.escape(exp)}</div><div class="heure">{hr}</div></div>'
        for e,t in prec: h+=f'<div class="prec"><div class="e">{html.escape(e)}</div><div class="h">{t}</div></div>'
        if reste: h+=f'<div class="prec reste"><div class="e">{T(f"+ {reste} autre(s) message(s) non lu(s)",f"+ {reste} more unread message(s)")}</div></div>'
        h+='</div>'
    h+=f'<div class="pied">{pied or T("Disparaît dans 24 s · cliquez pour ouvrir","Closes in 24 s · click to open")}</div></div>'
    return h
PRO=[(T('Service RH','HR department'),'11:52'),('Paul Bernard','11:30'),(T('Comptabilité','Accounting'),'10:48'),('Marie Leroy','10:15'),(T('Direction','Management'),'09:40')]
L=[('#378ADD','E',T('Messagerie pro','Work mail'),T('Secrétariat Martin','Front office'),'12:07',False,PRO,1),
   ('#E24B4A','G','Gmail perso','Jean Dupont','12:04',False,[(T('Club de tennis','Tennis club'),'08:12')]),
   ('#D85A30','N','Nordnet','n.martin@…','11:46',False),
   ('#185FA5','O','Outlook.com',T('connexion perdue','connection lost'),'11:40',True)]
L2=[('#378ADD','E',T('Messagerie pro','Work mail'),T('Secrétariat Martin','Front office'),'12:07',False,PRO[:2]),
   ('#E24B4A','G','Gmail perso','Jean Dupont','12:04',False)]
def page(nom, corps, w=None, h=None):
    open(f'/tmp/vues/{nom}_{lang}.html','w').write(f'<!doctype html><html><head><meta charset="utf-8"><style>{CSS}</style></head><body><div class="scene" id="s">{corps}</div></body></html>')
page('alerte_nuit', f'<div class="bureau" style="padding-bottom:70px">{alerte("nuit",L,survol=1)}<div class="barre"><img src="data:image/png;base64,{ICON}"> FRA &nbsp; 12:07</div></div>')
page('alerte_ivoire', alerte('ivoire',[L2[0],L[1],L[2]],pied=T('Épinglée · cliquez une ligne pour ouvrir la messagerie','Pinned · click a line to open the mailbox'),epingle=True))
menu=f'''<div class="bureau" style="width:640px;height:420px;padding:0"><div class="menu" style="right:20px;bottom:54px">
<div class="h">{T("Afficher les dernières alertes (7)","Show latest alerts (7)")}</div><div>{T("Vérifier maintenant","Check now")}</div><hr>
<div class="chk">{T("Annonce vocale","Voice announcement")}</div><div class="fl">{T("Pause","Pause")}</div><hr>
<div>{T("Réglages…","Settings…")}</div><div>{T("Aide","Help")}</div><div>{T("Rechercher une mise à jour","Check for updates")}</div><hr><div>{T("Quitter VeilleCourrier","Quit VeilleCourrier")}</div></div>
<div class="menu" style="right:316px;bottom:178px;width:220px"><div>{T("Pendant 1 heure","For 1 hour")}</div><div>{T("Jusqu'à demain 7 h","Until 7 am tomorrow")}</div><div class="gris">{T("Reprendre maintenant","Resume now")}</div></div>
<div class="barre"><img src="data:image/png;base64,{ICON}"> FRA &nbsp; 12:07</div></div>'''
page('menu', menu)
def fen(onglet, contenu, titre_f=None, modif=False):
    ongl=[T('Comptes','Accounts'),T('Affichage','Display'),T('Son','Sound'),T('Silence','Quiet times'),T('Confidentialité','Privacy'),T('Général','General'),T('Aide','Help')]
    nav=''.join(f'<div class="{"on" if i==onglet else ""}">{o}</div>' for i,o in enumerate(ongl))
    nav+=f'<div class="bas">{T("Aucun contenu de message<br>n&#39;est jamais téléchargé.","No message content<br>is ever downloaded.")}</div>'
    return f'''<div class="fen"><div class="tb"><img src="data:image/png;base64,{ICON}">{titre_f or T("VeilleCourrier — Réglages","VeilleCourrier — Settings")}<div class="sp"></div><span class="c">—</span><span class="c">☐</span><span class="c">✕</span></div>
<div class="ent"><img src="data:image/png;base64,{ICON}" style="width:32px;height:32px"><div class="nom">VeilleCourrier</div><div class="v">v1.1.0</div><div class="sp"></div><div class="sel {"on" if lang=="fr" else ""}">FR</div><div class="sel {"on" if lang=="en" else ""}">EN</div></div>
<div class="corps"><div class="nav">{nav}</div><div class="cont">{contenu}</div></div>
<div class="pied2"><div class="b or">{T("Enregistrer","Save")}</div><div class="b {"" if modif else "dis"}">{T("Annuler les modifications","Discard changes")}</div>{'<span style="color:#F2A93B;font-size:12.5px">'+T("● modifications non enregistrées","● unsaved changes")+'</span>' if modif else ''}<div style="flex:1"></div><div class="b">{T("Aperçu de l&#39;alerte","Preview alert")}</div><span style="color:#7FD19B">{T("● Surveillance active","● Watching")}</span></div></div>'''
def carte(coul,let,nom,info,ok=None):
    txt='#0B1630' if coul=='#F2A93B' else '#fff'
    c=f'<div class="carte"><div class="pt" style="background:{coul};color:{txt}">{let}</div><div class="info"><div class="nm">{nom}</div><div class="n">{info}</div></div><span class="cb">{T("Actif","On")}</span><div class="b or">{T("Modifier","Edit")}</div><div class="b">{T("Tester","Test")}</div><div class="b">↑</div><div class="b">↓</div><div class="b">{T("Supprimer","Delete")}</div></div>'
    if ok: c+=f'<div class="ok">✔ {ok}</div>'
    return c
cont=f'''<div class="t">{T("Comptes surveillés","Watched accounts")}</div><div class="n">{T("Chaque compte a sa couleur. Un clic sur une alerte ouvre la messagerie du compte.","Each account has its own colour. Clicking an alert opens that account's mailbox.")}</div>
{carte("#E24B4A","G","Gmail perso",T("Gmail · prenom.nom@gmail.com · Mot de passe d'application · immédiate (IDLE)","Gmail · first.last@gmail.com · App password · instant (IDLE)"),T("« INBOX » : 1 284 message(s)<br>✔ IDLE (alerte immédiate) disponible.","\"INBOX\": 1,284 message(s)<br>✔ IDLE (instant alert) available."))}
{carte("#378ADD","E",T("Messagerie pro","Work mail"),T("Exchange sur site (EWS) · Session Windows (Kerberos/NTLM) · relève 60 s","On-premises Exchange (EWS) · Windows session (Kerberos/NTLM) · polling 60 s"))}
{carte("#639922","I","Infomaniak",T("Infomaniak · contact@exemple.com · Mot de passe d'application · immédiate (IDLE)","Infomaniak · contact@example.com · App password · instant (IDLE)"))}
{carte("#185FA5","O","Outlook.com",T("Outlook.com / Hotmail / Live · moi@outlook.fr · OAuth2 Microsoft (navigateur) · immédiate (IDLE)","Outlook.com / Hotmail / Live · me@outlook.com · OAuth2 Microsoft (browser) · instant (IDLE)"))}
<div style="margin-top:10px;display:flex;gap:10px;align-items:center"><span style="color:#F7D08A">{T("Ajouter un compte :","Add an account:")}</span><div class="ch" style="width:280px">{T("Choisir le fournisseur…","Choose the provider…")} &nbsp;⏷</div></div>'''
page('reglages_comptes', fen(0,cont))
sw=''.join(f'<span class="sw" style="background:{c};{"border:2.5px solid #F2A93B" if c=="#E24B4A" else ""}"></span>' for c in ['#E24B4A','#E8892B','#F2A93B','#639922','#1D9E75','#378ADD','#185FA5','#7F77DD','#D4537E','#878787'])
ed=f'''<div class="t">{T("Nouveau compte","New account")}</div>
<div style="display:flex;gap:10px;align-items:center">{T("Fournisseur","Provider")}<div class="ch" style="width:300px">Gmail &nbsp;⏷</div></div>
<div class="enc">{T("Mot de passe d'application obligatoire : activez la validation en deux étapes puis créez-le sur myaccount.google.com/apppasswords. Comptes Google Workspace : OAuth2 uniquement.","An app password is required: turn on 2-Step Verification, then create one at myaccount.google.com/apppasswords. Google Workspace accounts: OAuth2 only.")}</div>
<div class="grille">
<div>{T("Nom affiché","Display name")}</div><div style="display:flex;gap:10px;align-items:center"><div class="ch" style="width:260px">Gmail perso</div><span class="cb">{T("Compte actif","Account on")}</span></div>
<div>{T("Serveur IMAP","IMAP server")}</div><div style="display:flex;gap:10px;align-items:center"><div class="ch" style="width:260px">imap.gmail.com</div>Port<div class="ch" style="width:60px">993</div><span class="n">{T("TLS obligatoire","TLS required")}</span></div>
<div>{T("Identification","Sign-in")}</div><div class="ch" style="width:300px">{T("Mot de passe d'application","App password")} &nbsp;⏷</div>
<div>{T("Identifiant","User name")}</div><div class="ch" style="width:300px">prenom.nom@gmail.com</div>
<div>{T("Mot de passe d'application","App password")}</div><div style="display:flex;gap:10px;align-items:center"><div class="ch" style="width:260px">••••••••••••••••</div><span class="n">{T("chiffré DPAPI, jamais réaffiché","DPAPI-encrypted, never shown again")}</span></div>
<div>{T("Couleur et lettre","Colour and letter")}</div><div>{sw} <span class="ch" style="display:inline-flex;width:28px">G</span></div>
<div>{T("Surveillance","Watching")}</div><div><span class="rad on">{T("Immédiate (IDLE, recommandé)","Instant (IDLE, recommended)")}</span><span class="rad">{T("Relève toutes les","Poll every")}</span></div>
<div>{T("Dossiers","Folders")}</div><div class="ch" style="width:300px">INBOX</div>
<div>{T("Ouvrir au clic","Open on click")}</div><div class="ch" style="width:340px">https://mail.google.com/</div>
<div>{T("Annonce vocale","Voice announcement")}</div><div style="display:flex;gap:10px;align-items:center"><span class="cb">{T("pour ce compte, nom prononcé :","for this account, spoken name:")}</span><div class="ch" style="width:180px">Gmail</div></div>
<div>{T("Expéditeurs importants","Important senders")}</div><div class="ch ph" style="width:420px;height:44px;align-items:flex-start;padding-top:3px">@societe-exemple.fr</div>
</div>
<div style="display:flex;gap:10px;margin-top:12px"><div class="b or">{T("Valider","OK")}</div><div class="b">{T("Annuler","Cancel")}</div><div class="b">{T("Tester la connexion","Test the connection")}</div></div>'''
page('reglages_edition', fen(0,ed,modif=True))
conf=f'''<div class="t">{T("Ce qui est affiché de l'expéditeur","What is shown of the sender")}</div>
<div style="margin:6px 0"><span class="rad">{T("Nom et adresse complète","Full name and address")}</span><span class="n">→ Jean Dupont &lt;jean.dupont@exemple.fr&gt;</span></div>
<div style="margin:6px 0"><span class="rad on">{T("Nom seul (recommandé)","Name only (recommended)")}</span><span class="n">→ Jean Dupont</span></div>
<div style="margin:6px 0"><span class="rad">{T("Initiales seulement","Initials only")}</span><span class="n">→ J. D.</span></div>
<div style="margin:6px 0"><span class="rad">{T("Masqué (« Nouveau message »)","Hidden (\"New message\")")}</span><span class="n">→ {T("Nouveau message","New message")}</span></div>
<div class="t" style="margin-top:14px">{T("Garanties","Guarantees")}</div>
''' + ''.join(f'<div class="p">•&nbsp; {x}</div>' for x in [T("Seul l'en-tête « De » des nouveaux messages est lu : ni objet, ni contenu, ni pièce jointe.","Only the \"From\" header of new messages is read: no subject, content or attachment."),T("Boîtes ouvertes en lecture seule : aucun message n'est marqué comme lu.","Mailboxes opened read-only: no message is marked as read."),T("TLS obligatoire, certificat toujours vérifié.","TLS required, certificate always checked."),T("Mots de passe et jetons chiffrés par DPAPI (session Windows).","Passwords and tokens encrypted with DPAPI (Windows session)."),T("Historique en mémoire seulement ; journal sans aucun expéditeur.","History in memory only; log without any sender."),T("Aucune télémétrie, aucune connexion hors des serveurs déclarés.","No telemetry, no connection beyond the servers you entered.")]) + f'''
<div style="margin-top:12px"><span class="cb">{T("Tenir un journal technique (états de connexion et erreurs)","Keep a technical log (connection states and errors)")}</span></div>
<div style="margin-top:12px"><span class="b">{T("Supprimer tous les secrets enregistrés","Delete all stored secrets")}</span></div>'''
page('reglages_confidentialite', fen(4,conf))
aide=f'''<div class="h1">{T("VeilleCourrier — aide","VeilleCourrier — help")}</div><div class="regle"></div>
<div class="h2">{T("5. Les mots de passe d'application (indispensables)","5. App passwords (required)")}</div>
<div class="p">{T("La plupart des fournisseurs refusent désormais votre mot de passe habituel dans un logiciel autre que le leur. Ils demandent un <b>mot de passe d'application</b> : un mot de passe dédié à un seul logiciel, que l'on peut supprimer à tout moment.","Most providers now refuse your usual password in software other than their own. They ask for an <b>app password</b>: a password dedicated to one program, which you can delete at any time.")}</div>
<div class="h3">Gmail</div>
<div class="pu">{T("Activez la <b>validation en deux étapes</b> : Compte Google &gt; Sécurité &gt; Validation en deux étapes.","Turn on <b>2-Step Verification</b>: Google Account &gt; Security &gt; 2-Step Verification.")}</div>
<div class="pu">{T("Ouvrez ensuite directement la page <code>myaccount.google.com/apppasswords</code>.","Then open the page <code>myaccount.google.com/apppasswords</code> directly.")}</div>
<div class="pu">{T("Dans VeilleCourrier : serveur <code>imap.gmail.com</code>, port 993, mot de passe = le code de 16 lettres.","In VeilleCourrier: server <code>imap.gmail.com</code>, port 993, password = the 16-letter code.")}</div>
<div class="enc">{T("Comptes <b>Google Workspace</b> : Google n'accepte plus aucun mot de passe d'application depuis mai 2025. Utilisez OAuth2.","<b>Google Workspace</b> accounts: Google has not accepted any app password since May 2025. Use OAuth2.")}</div>
<div class="h3">Infomaniak</div>
<div class="pu">{T("Le mot de passe à utiliser est celui <b>créé pour l'adresse mail</b> dans le Manager Infomaniak, pas celui de votre compte Infomaniak.","The password to use is the one <b>created for the mail address</b> in the Infomaniak Manager, not your Infomaniak account password.")}</div>
<div class="h3">Orange</div>
<div class="pu">{T("Espace client &gt; <b>Infos personnelles &gt; Connexion et sécurité &gt; Mot de passe pour logiciels et applications de messagerie tiers</b>.","Customer area &gt; <b>Personal info &gt; Sign-in and security &gt; Password for third-party mail software and apps</b>.")}</div>'''
page('reglages_aide', fen(6,aide))

# --- Volet latéral : replié (liseré + marques) puis ouvert ---
def lisere(marques):
    m=''.join(f'<div style="width:9px;height:9px;border-radius:50%;background:{c};margin:0 auto 6px"></div>' for c in marques)
    return f'<div style="position:absolute;right:0;top:120px;width:12px;height:210px;background:#0B1630;border-left:3px solid #F2A93B;border-top:3px solid #F2A93B;border-bottom:3px solid #F2A93B;padding-top:14px">{m}</div>'
replie=f'<div class="bureau" style="width:520px;height:460px;padding:0;position:relative;overflow:hidden">{lisere(["#E24B4A","#378ADD"])}<div style="position:absolute;right:26px;top:210px;color:#fff;font-size:12px;text-align:right;text-shadow:0 1px 2px #000">{T("Liseré au bord de l&#39;écran :<br>une marque par compte ayant du nouveau","Strip at the screen edge:<br>one mark per account with new mail")} →</div><div class="barre"><img src="data:image/png;base64,{ICON}"> FRA &nbsp; 12:07</div></div>'
ouvert=f'<div class="bureau" style="width:520px;height:460px;padding:0;position:relative;overflow:hidden"><div style="position:absolute;right:0;top:60px">{alerte("nuit",L2,pied=T("Se replie quand la souris s&#39;éloigne · cliquez pour ouvrir","Folds away when the mouse leaves · click to open"),survol=0)}</div><div style="position:absolute;right:120px;top:330px;color:#fff;font-size:12px;text-shadow:0 1px 2px #000">{T("Souris poussée contre le bord (500 ms) : le volet s&#39;ouvre","Mouse pushed against the edge (500 ms): the panel opens")}</div><div class="barre"><img src="data:image/png;base64,{ICON}"> FRA &nbsp; 12:07</div></div>'
page('volet_lateral', f'<div style="display:flex;gap:24px">{replie}{ouvert}</div>')
# --- Zoom 160 % ---
page('alerte_zoom', f'<div style="zoom:1.6">{alerte("nuit",L2,pied=T("Zoom 160 % · Disparaît dans 24 s","Zoom 160% · Closes in 24 s"))}</div>')
