import sys, re, datetime
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import mm
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_CENTER, TA_LEFT
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (BaseDocTemplate, PageTemplate, Frame, Paragraph, Spacer, Image, Table, TableStyle,
                                PageBreak, NextPageTemplate, KeepTogether, CondPageBreak)
from reportlab.platypus.tableofcontents import TableOfContents
from fontTools.ttLib import TTFont as FT
from PIL import Image as PI

lang = sys.argv[1]; out = sys.argv[2]
T = (lambda f,e: f) if lang=='fr' else (lambda f,e: e)
G='/usr/share/fonts/truetype/google-fonts/ofl/crimsontext/'
pdfmetrics.registerFont(TTFont('Crimson', G+'CrimsonText-Regular.ttf'))
pdfmetrics.registerFont(TTFont('Crimson-B', G+'CrimsonText-Bold.ttf'))
pdfmetrics.registerFont(TTFont('Crimson-SB', G+'CrimsonText-SemiBold.ttf'))
pdfmetrics.registerFont(TTFont('Crimson-I', G+'CrimsonText-Italic.ttf'))
pdfmetrics.registerFont(TTFont('DejaVu', '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'))
pdfmetrics.registerFont(TTFont('Mono', '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf'))
from reportlab.pdfbase.pdfmetrics import registerFontFamily
registerFontFamily('Crimson', normal='Crimson', bold='Crimson-B', italic='Crimson-I', boldItalic='Crimson-B')
CMAP = set(FT(G+'CrimsonText-Regular.ttf').getBestCmap().keys())

NUIT=colors.HexColor('#0B1630'); NUIT2=colors.HexColor('#13224A'); OR=colors.HexColor('#F2A93B'); OR_F=colors.HexColor('#A86312')
OR_P=colors.HexColor('#F7D08A'); IVOIRE=colors.HexColor('#FBF7EE'); GRIS=colors.HexColor('#4A5778'); OR_B=colors.HexColor('#C8913A')
W,H = A4

def esc(s): return s.replace('&','&amp;').replace('<','&lt;').replace('>','&gt;')
def repli(s):
    # caractères absents de Crimson -> DejaVu
    o=[]; 
    for ch in s:
        o.append(ch if (ord(ch) in CMAP or ch in '\n') else f'<font name="DejaVu" size="9">{ch}</font>')
    return ''.join(o)
def inline(s):
    parts=re.split(r'(`[^`]*`)', s); r=''
    for p in parts:
        if p.startswith('`') and p.endswith('`') and len(p)>=2:
            r+=f'<font name="Mono" size="8.6" color="#8A4E0C" backColor="#F2EAD8">{esc(p[1:-1])}</font>'
        else:
            e=esc(p); e=re.sub(r'\*\*(.+?)\*\*', r'<b>\1</b>', e); r+=repli(e)
    return r

st = {
 'corps': ParagraphStyle('corps', fontName='Crimson', fontSize=11.6, leading=15.6, textColor=NUIT, spaceAfter=5),
 'h1': ParagraphStyle('h1', fontName='Crimson-SB', fontSize=27, leading=31, textColor=NUIT, spaceAfter=2),
 'h2': ParagraphStyle('h2', fontName='Crimson-SB', fontSize=17.5, leading=21, textColor=OR_F, spaceBefore=12, spaceAfter=5),
 'h3': ParagraphStyle('h3', fontName='Crimson-B', fontSize=13.5, leading=17, textColor=NUIT, spaceBefore=7, spaceAfter=3),
 'puce': ParagraphStyle('puce', fontName='Crimson', fontSize=11.6, leading=15.4, textColor=NUIT, leftIndent=16, bulletIndent=4, spaceAfter=3),
 'note': ParagraphStyle('note', fontName='Crimson-I', fontSize=11.2, leading=15, textColor=colors.HexColor('#5A3A0A')),
 'code': ParagraphStyle('code', fontName='Mono', fontSize=9, leading=13, textColor=OR_P),
 'leg': ParagraphStyle('leg', fontName='Crimson-I', fontSize=10.2, leading=13, textColor=GRIS, alignment=TA_CENTER, spaceAfter=10),
}

class Doc(BaseDocTemplate):
    def afterFlowable(self, f):
        if isinstance(f, Paragraph) and f.style.name in ('h1','h2'):
            txt=re.sub('<[^>]+>','',f.getPlainText() if hasattr(f,'getPlainText') else f.text)
            lvl=0 if f.style.name=='h1' else 1
            key='k%d'%id(f); self.canv.bookmarkPage(key)
            self.canv.addOutlineEntry(txt, key, level=lvl, closed=lvl>0)
            self.notify('TOCEntry',(lvl,txt,self.page,key))

def couverture(c, d):
    c.saveState()
    c.setFillColor(NUIT); c.rect(0,0,W,H,fill=1,stroke=0)
    # dégradé simulé
    for i in range(60):
        c.setFillColor(colors.Color(0.07+0.0012*i,0.13+0.0018*i,0.29+0.003*i, alpha=0.035)); c.circle(W/2,H*0.62,300-i*4.5,fill=1,stroke=0)
    c.setStrokeColor(OR); 
    for i in range(6):
        c.setStrokeAlpha(0.10+0.04*i); c.setLineWidth(0.6); c.circle(W/2,H*0.62,70+i*26,fill=0,stroke=1)
    c.setStrokeAlpha(1); c.setFillAlpha(1)
    c.drawImage('/home/user/veillecourrier/assets/veillecourrier.png', W/2-55*mm/2, H*0.62-55*mm/2, 55*mm,55*mm, mask='auto')
    c.setFillColor(OR); c.setFont('Crimson-SB',46); c.drawCentredString(W/2,H*0.39,'VeilleCourrier')
    c.setFillColor(OR); c.rect(W/2-45*mm,H*0.375,90*mm,0.8,fill=1,stroke=0)
    c.setFillColor(colors.HexColor('#EEF1F7')); c.setFont('Crimson',17)
    c.drawCentredString(W/2,H*0.345,T('Alerte discrète de nouveaux courriers','Discreet new-mail alerts'))
    c.setFillColor(colors.HexColor('#A9B4CC')); c.setFont('Crimson-I',13)
    c.drawCentredString(W/2,H*0.318,T('Documentation utilisateur et technique','User and technical documentation'))
    c.setFont('Crimson',11.5); c.setFillColor(OR_P)
    c.drawCentredString(W/2,28*mm,T('Version 1.2.1  ·  Décembre 2026  ·  Windows 10 et 11','Version 1.2.1  ·  December 2026  ·  Windows 10 and 11'))
    c.setFillColor(OR); c.rect(0,0,W,3,fill=1,stroke=0); c.rect(0,H-3,W,3,fill=1,stroke=0)
    c.restoreState()

def page(c, d):
    c.saveState()
    c.setFillColor(IVOIRE); c.rect(0,0,W,H,fill=1,stroke=0)
    c.setFillColor(NUIT); c.rect(0,H-13*mm,W,13*mm,fill=1,stroke=0)
    c.setFillColor(OR); c.rect(0,H-13*mm-1.2,W,1.2,fill=1,stroke=0)
    c.drawImage('/home/user/veillecourrier/assets/veillecourrier.png', 18*mm, H-10.5*mm, 8*mm, 8*mm, mask='auto')
    c.setFont('Crimson-SB',12); c.setFillColor(OR); c.drawString(29*mm,H-8.3*mm,'VeilleCourrier')
    c.setFont('Crimson-I',10); c.setFillColor(colors.HexColor('#A9B4CC')); c.drawRightString(W-18*mm,H-8.3*mm,T('Documentation 1.2.1','Documentation 1.2.1'))
    c.setStrokeColor(OR_B); c.setLineWidth(0.5); c.line(18*mm,14*mm,W-18*mm,14*mm)
    c.setFont('Crimson',10); c.setFillColor(GRIS); c.drawCentredString(W/2,9*mm,str(d.page))
    c.restoreState()

doc = Doc(out, pagesize=A4, title='VeilleCourrier — '+T('Documentation','Documentation'), author='laboseb', subject=T('Alerte discrète de nouveaux courriers','Discreet new-mail alerts'))
cadre = Frame(20*mm, 20*mm, W-40*mm, H-42*mm, id='f')
doc.addPageTemplates([PageTemplate('couv',[Frame(0,0,W,H,id='c')],onPage=couverture), PageTemplate('page',[cadre],onPage=page)])

def image(nom, legende, larg=165):
    p=f'/tmp/vues/{nom}_{lang}.png'; w,h=PI.open(p).size
    lw=min(larg*mm, W-40*mm); lh=lw*h/w
    if lh>175*mm: lh=175*mm; lw=lh*w/h
    return KeepTogether([Spacer(1,4), Image(p,lw,lh), Paragraph(repli(esc(legende)), st['leg'])])

def note(txt):
    t=Table([[Paragraph(inline(txt), st['note'])]], colWidths=[W-40*mm])
    t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,-1),colors.HexColor('#F5E9CF')),('LINEBEFORE',(0,0),(0,-1),3,OR),
        ('LEFTPADDING',(0,0),(-1,-1),10),('RIGHTPADDING',(0,0),(-1,-1),10),('TOPPADDING',(0,0),(-1,-1),6),('BOTTOMPADDING',(0,0),(-1,-1),7)]))
    return KeepTogether([t, Spacer(1,6)])
def code(lignes):
    t=Table([[Paragraph('<br/>'.join(esc(l) for l in lignes), st['code'])]], colWidths=[W-40*mm])
    t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,-1),NUIT),('LINEBEFORE',(0,0),(0,-1),3,OR),('LEFTPADDING',(0,0),(-1,-1),10),('TOPPADDING',(0,0),(-1,-1),7),('BOTTOMPADDING',(0,0),(-1,-1),8)]))
    return [t, Spacer(1,6)]
def h1(t):
    r=Table([['']],colWidths=[60*mm],rowHeights=[1.6]); r.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,-1),OR)]))
    r.hAlign='LEFT'
    return [Paragraph(repli(esc(t)), st['h1']), r, Spacer(1,10)]

IMAGES = {
 '2.': [('alerte_nuit',T("Style « carte dans un coin » (thème bleu nuit et or) : un bloc par compte, le plus récent en haut, ses messages précédents en plus petit ; survol du 2e bloc, compte Outlook.com en erreur (rond creux).","\"Card in a corner\" style (midnight blue and gold theme): one block per account, most recent on top, earlier messages in smaller text; 2nd block hovered, Outlook.com account failing (hollow dot).")),
        ('alerte_ivoire',T("Thème « Ivoire et bleu nuit », alerte épinglée.","\"Ivory and midnight blue\" theme, pinned alert.")),
        ('volet_lateral',T("Style « volet latéral » : le liseré et ses marques (à gauche), le volet ouvert quand la souris bute sur le bord (à droite).","\"Side panel\" style: the strip and its marks (left), the panel opened when the mouse pushes against the edge (right).")),
        ('alerte_zoom',T("Zoom de l'alerte à 160 % pour un meilleur confort de lecture.","Alert zoomed to 160% for easier reading.")),
        ('reglages_affichage',T("Onglet Affichage (vue réelle) : style d'alerte, thème, zoom, nombre de comptes et de messages précédents.","Display tab (actual view): alert style, theme, zoom, number of accounts and earlier messages.")),
        ('reglages_ivoire',T("La fenêtre des réglages suit le thème choisi : ici « Ivoire et bleu nuit » (vue réelle).","The settings window follows the chosen theme: here \"Ivory and midnight blue\" (actual view)."))],
 '3.': [('menu',T("Menu de l'icône (clic droit) et sous-menu Pause.","Icon menu (right-click) and Pause submenu."))],
 '4.': [('reglages_comptes',T("Onglet Comptes (vue réelle) : une carte par compte, résultat du dernier test (réussi ou en échec).","Accounts tab (actual view): one card per account, result of the last test (passed or failed).")),
        ('reglages_edition',T("Éditeur de compte Gmail (vue réelle) : conseil du fournisseur, mot de passe d'application chiffré.","Gmail account editor (actual view): provider advice, encrypted app password."))],
 '14.': [('reglages_general',T("Onglet Général (vue réelle) : recherche et installation automatique des mises à jour.","General tab (actual view): automatic update check and installation."))],
 '9.': [('reglages_confidentialite',T("Onglet Confidentialité (vue réelle) : mode d'affichage de l'expéditeur et garanties.","Privacy tab (actual view): sender display mode and guarantees."))],
}

def convertir(md, story, premier_h1=None, aide=False):
    import importlib
    lignes=md.split('\n'); para=[]; attente=[]; i=0
    def vider():
        if para: story.append(Paragraph(inline(' '.join(para)), st['corps'])); para.clear()
    def poser_images():
        for nom,leg in attente: story.append(image(nom,leg))
        attente.clear()
    while i < len(lignes):
        l=lignes[i]; t=l.strip()
        if t.startswith('```'):
            vider(); bloc=[]; i+=1
            while i<len(lignes) and not lignes[i].strip().startswith('```'): bloc.append(lignes[i]); i+=1
            story.extend(code(bloc))
        elif t.startswith('# '):
            vider(); poser_images(); story.extend(h1(premier_h1 or t[2:]))
            if aide:
                pass
        elif t.startswith('## '):
            vider(); poser_images()
            story.append(CondPageBreak(45*mm)); story.append(Paragraph(repli(esc(t[3:])), st['h2']))
            for k,v in IMAGES.items():
                if aide and t[3:].startswith(k): attente.extend(v)
        elif t.startswith('### '):
            vider(); story.append(Paragraph(repli(esc(t[4:])), st['h3']))
        elif t.startswith('- '):
            vider(); story.append(Paragraph(inline(t[2:]), st['puce'], bulletText='◆'))
        elif t.startswith('> '):
            vider(); story.append(note(t[2:]))
        elif not t: vider()
        else: para.append(t)
        i+=1
    vider(); poser_images()

st['puce'].bulletFontName='DejaVu'; st['puce'].bulletFontSize=7; st['puce'].bulletColor=OR

story=[NextPageTemplate('page'), PageBreak()]
toc=TableOfContents(); toc.dotsMinLevel=0
toc.levelStyles=[ParagraphStyle('t0',fontName='Crimson-SB',fontSize=13.5,leading=20,textColor=NUIT,spaceBefore=6),
                 ParagraphStyle('t1',fontName='Crimson',fontSize=11,leading=14.5,textColor=GRIS,leftIndent=14)]
story.extend(h1(T('Sommaire','Contents'))); story.append(toc); story.append(PageBreak())
# Présentation
story.extend(h1(T('Présentation','Overview')))
story.append(Paragraph(inline(T(
 "VeilleCourrier est un petit utilitaire résident pour Windows 10 et 11. Il surveille un ou plusieurs comptes de messagerie et, à l'arrivée d'un courrier, affiche quelques secondes près de l'horloge un **point de la couleur du compte** suivi du **nom de l'expéditeur**. En option, une annonce vocale prévient : « Vous avez un nouveau courrier sur Gmail ».",
 "VeilleCourrier is a small resident utility for Windows 10 and 11. It watches one or more mail accounts and, when a message arrives, shows for a few seconds near the clock a **dot in the account's colour** followed by the **sender's name**. Optionally, a voice announces: \"You have new mail on Gmail\".")), st['corps']))
story.append(Paragraph(inline(T(
 "Par conception, **le contenu des messages n'est jamais téléchargé** : seul l'expéditeur est lu, en lecture seule, par une connexion chiffrée. Pour lire le message, on ouvre sa messagerie habituelle (un clic sur l'alerte suffit).",
 "By design, **message content is never downloaded**: only the sender is read, read-only, over an encrypted connection. To read the message, open your usual mail application (one click on the alert is enough).")), st['corps']))
story.append(image('alerte_nuit',T("L'alerte VeilleCourrier, au-dessus de la zone de notification.","The VeilleCourrier alert, above the notification area.")))
for b in [T('Gmail, Infomaniak, Orange, Yahoo, iCloud, Free, SFR, Nordnet, La Poste et tout serveur IMAP (TLS).','Gmail, Infomaniak, Orange, Yahoo, iCloud, Free, SFR, Nordnet, La Poste and any IMAP server (TLS).'),
          T('Outlook.com / Hotmail et Google Workspace par OAuth2.','Outlook.com / Hotmail and Google Workspace through OAuth2.'),
          T('Exchange sur site par EWS, avec la session Windows (aucun mot de passe stocké).','On-premises Exchange through EWS, with the Windows session (no password stored).'),
          T('Trois styles d\'alerte : carte dans un coin, fenêtre flottante, volet latéral discret à liseré ; zoom de 80 à 250 %.','Three alert styles: corner card, floating window, discreet side panel with a strip; zoom from 80 to 250%.'),
          T('Deux thèmes : bleu nuit et or, ou ivoire et bleu nuit.','Two themes: midnight blue and gold, or ivory and midnight blue.'),
          T('Un message lu ailleurs (webmail, Outlook, Thunderbird…) disparaît de l\'alerte.','A message read elsewhere (webmail, Outlook, Thunderbird…) leaves the alert.'),
          T('Mises à jour automatiques depuis les Releases GitHub du projet.','Automatic updates from the project\'s GitHub Releases.'),
          T('Interface et aide intégrée en français et en anglais.','Interface and built-in help in French and English.')]:
    story.append(Paragraph(inline(b), st['puce'], bulletText='◆'))
story.append(PageBreak())
aide=open(f'/home/user/veillecourrier/docs/aide_{lang}.md').read()
convertir(aide, story, premier_h1=T('Guide utilisateur','User guide'), aide=True)
story.append(CondPageBreak(120*mm))
story.append(Paragraph(T("Aide en ligne intégrée","Built-in online help"), st['h2']))
story.append(Paragraph(inline(T("Ce guide est aussi disponible dans l'application : onglet **Aide** des réglages, ou **Aide** dans le menu de l'icône.","This guide is also available in the application: **Help** tab of the settings, or **Help** in the icon menu.")), st['corps']))
story.append(image('reglages_aide',T("L'aide en ligne, dans la fenêtre des réglages (vue réelle).","The online help, in the settings window (actual view).")))
story.append(PageBreak())
tech=open(f'/home/user/veillecourrier/docs/technique_{lang}.md').read()
convertir(tech, story)
doc.multiBuild(story)
print('ok', out)
