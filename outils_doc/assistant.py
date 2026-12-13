import cairocffi as cairo, math, sys
from PIL import Image
def hexc(h): return tuple(int(h[i:i+2],16)/255 for i in (1,3,5))
def grande(w,h,out):
    s=cairo.ImageSurface(cairo.FORMAT_RGB24,w,h); c=cairo.Context(s)
    g=cairo.LinearGradient(0,0,0,h); g.add_color_stop_rgb(0,*hexc('#13224A')); g.add_color_stop_rgb(1,*hexc('#060D20'))
    c.rectangle(0,0,w,h); c.set_source(g); c.fill()
    for i in range(7):
        c.set_source_rgba(*hexc('#F2A93B'),0.06+0.02*i); c.set_line_width(1.2)
        c.arc(w*0.5,h*0.36,40+i*18,0,2*math.pi); c.stroke()
    ic=cairo.ImageSurface.create_from_png('/home/claude/veillecourrier/assets/veillecourrier.png')
    c.save(); sc=(w*0.62)/512; c.translate(w*0.19,h*0.36-256*sc); c.scale(sc,sc); c.set_source_surface(ic,0,0); c.paint(); c.restore()
    c.set_source_rgb(*hexc('#F2A93B')); c.select_font_face('Open Sans',0,1); c.set_font_size(17)
    t='VeilleCourrier'; e=c.text_extents(t); c.move_to((w-e[2])/2,h*0.66); c.show_text(t)
    c.rectangle(w*0.25,h*0.69,w*0.5,1.2); c.fill()
    c.set_source_rgb(*hexc('#A9B4CC')); c.select_font_face('Open Sans',0,0); c.set_font_size(10)
    for i,t in enumerate(['alerte discrète','de nouveaux courriers']):
        e=c.text_extents(t); c.move_to((w-e[2])/2,h*0.75+i*14); c.show_text(t)
    s.write_to_png('/tmp/a.png'); Image.open('/tmp/a.png').convert('RGB').save(out)
def petite(n,out):
    from PIL import Image
    im=Image.open('/home/claude/veillecourrier/assets/veillecourrier.png').resize((n,n),Image.LANCZOS)
    bg=Image.new('RGB',(n,n),(255,255,255)); bg.paste(im,(0,0),im); bg.save(out)
for f,(w,h) in [('assistant_grand_100.bmp',(164,314)),('assistant_grand_200.bmp',(328,628))]: grande(w,h,'/home/claude/veillecourrier/installateur/'+f)
petite(55,'/home/claude/veillecourrier/installateur/assistant_petit_100.bmp'); petite(110,'/home/claude/veillecourrier/installateur/assistant_petit_200.bmp')
