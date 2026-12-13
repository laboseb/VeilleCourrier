import cairocffi as cairo, math, sys
from PIL import Image
def hexc(h): return tuple(int(h[i:i+2],16)/255 for i in (1,3,5))
def rr(c,x,y,w,h,r):
    c.new_sub_path(); c.arc(x+w-r,y+r,r,-math.pi/2,0); c.arc(x+w-r,y+h-r,r,0,math.pi/2)
    c.arc(x+r,y+h-r,r,math.pi/2,math.pi); c.arc(x+r,y+r,r,math.pi,1.5*math.pi); c.close_path()
def rendu(n, fond=True):
    s=cairo.ImageSurface(cairo.FORMAT_ARGB32,n,n); c=cairo.Context(s); c.scale(n/256,n/256)
    if fond:
        g=cairo.RadialGradient(128,100,10,128,128,190)
        g.add_color_stop_rgb(0,*hexc('#22386E')); g.add_color_stop_rgb(1,*hexc('#08112A'))
        rr(c,8,8,240,240,52); c.set_source(g); c.fill_preserve()
        c.set_line_width(6 if n>=48 else 12); gb=cairo.LinearGradient(0,0,256,256)
        gb.add_color_stop_rgb(0,*hexc('#F7D08A')); gb.add_color_stop_rgb(1,*hexc('#B8761E')); c.set_source(gb); c.stroke()
    # enveloppe
    gold=cairo.LinearGradient(40,60,216,200); gold.add_color_stop_rgb(0,*hexc('#FBE3A8')); gold.add_color_stop_rgb(.5,*hexc('#F2A93B')); gold.add_color_stop_rgb(1,*hexc('#D9791F'))
    lw = 12 if n>=48 else (18 if n>=24 else 22)
    rr(c,40,72,176,122,16); c.set_source_rgb(*hexc('#13224A')); c.fill_preserve(); c.set_source(gold); c.set_line_width(lw); c.stroke()
    c.move_to(50,84); c.line_to(128,146); c.line_to(206,84); c.set_line_join(cairo.LINE_JOIN_ROUND); c.set_line_cap(cairo.LINE_CAP_ROUND); c.set_source(gold); c.set_line_width(lw); c.stroke()
    # point lumineux
    cx,cy,r=192,70,34
    if n>=48:
        halo=cairo.RadialGradient(cx,cy,r*0.6,cx,cy,r*1.9); halo.add_color_stop_rgba(0,*hexc('#F2A93B'),0.55); halo.add_color_stop_rgba(1,*hexc('#F2A93B'),0)
        c.arc(cx,cy,r*1.9,0,2*math.pi); c.set_source(halo); c.fill()
    dot=cairo.RadialGradient(cx-10,cy-10,4,cx,cy,r); dot.add_color_stop_rgb(0,*hexc('#FFD37A')); dot.add_color_stop_rgb(1,*hexc('#E8752B'))
    c.arc(cx,cy,r,0,2*math.pi); c.set_source(dot); c.fill_preserve(); c.set_source_rgb(*hexc('#FFF1C9')); c.set_line_width(7 if n>=48 else 12); c.stroke()
    s.flush(); return Image.frombuffer('RGBA',(n,n),bytes(s.get_data()),'raw','BGRA',0,1).copy()
sizes=[16,20,24,32,40,48,64,128,256]
imgs=[rendu(n) for n in sizes]
imgs[-1].save(sys.argv[1], format='ICO', sizes=[(n,n) for n in sizes], append_images=imgs[:-1])
rendu(512).save(sys.argv[2])
