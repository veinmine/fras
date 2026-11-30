import json, math, sys, os
sys.path.insert(0, '/home/zyla/git/fras-styles/art/styles/tools')
from tex import png, grid, hx
OUT='/tmp/claude-1000/-home-zyla-git-fras/19338321-bbd6-4825-a1a9-0c976f704959/scratchpad/gauges'
T='/home/zyla/git/fras-styles/assets/fras/textures/block/brass'
# a zoned dial: cream face, green / amber / red arcs on the 270 deg sweep, bold ticks, brass rim
px=grid(hx('#efe3c2'))
for y in range(16):
    for x in range(16):
        d=math.hypot(x-7.5,y-7.5)
        if d>7.0: px[y][x]=hx('#c9973c'); continue
        if 5.0<d<6.6:
            th=math.degrees(math.atan2(-(x-7.5), -(y-7.5)))  # needle frame: dir=(-sin,-cos)
            f=(135-th)/270
            if f>1: f-=360/270
            if 0<=f<=1:
                px[y][x]=hx('#3f8a3a') if f<0.6 else (hx('#d9a520') if f<0.8 else hx('#b0302a'))
for i in range(9):
    f=i/8; th=math.radians(135-270*f); dx,dz=-math.sin(th),-math.cos(th)
    for r in (3.8,4.6):
        px[int(round(7.5+dz*r))][int(round(7.5+dx*r))]=hx('#1d1712')
for (x,y) in ((7,7),(8,7),(7,8),(8,8)): px[y][x]=hx('#1d1712')
png(f'{OUT}/dial_zones.png',px)
# a column gauge's glass: cream scale with ticks, filled red to 60%
px=grid(hx('#efe3c2'))
for y in range(16):
    for x in range(16):
        if y>=6: px[y][x]=hx('#b0302a') if x%5 else hx('#8a201c')
    if y%3==0: px[y][0]=px[y][15]=hx('#1d1712')
png(f'{OUT}/column.png',px)
def tex(n, path=None): return {"res": f"mock:{n}", "file": path or f"{T}/{n}.png"}
TX={k:tex(k) for k in ["brass","brass_rivets","iron_dark","steel","copper","trim","dial","wood_axle","wood_axle_end","cream"]}
TX["zones"]=tex("zones",f"{OUT}/dial_zones.png"); TX["column"]=tex("column",f"{OUT}/column.png"); TX["hot"]=tex("hot")
px=grid(hx('#ff5a3a')); png(f'{OUT}/lamp_on.png',px); px=grid(hx('#5a2a20')); png(f'{OUT}/lamp_off.png',px)
TX["lamp_on"]=tex("lamp_on",f"{OUT}/lamp_on.png"); TX["lamp_off"]=tex("lamp_off",f"{OUT}/lamp_off.png")
DIRS=("north","south","east","west","up","down")
def E(n,f,t,tx,rot=None,skip=(),**per):
    faces={d:per.get(d,tx) for d in DIRS if d not in skip}
    faces.update({k:v for k,v in per.items() if k in DIRS})
    e={"name":n,"from":list(f),"to":list(t),"faces":faces}
    if rot: e["rotation"]={"axis":rot[0],"angle":rot[1],"origin":list(rot[2])}
    return e

import math
def around(name, r0, r1, half, y0, y1, tx, n, offset=0.0):
    out=[]
    for k in range(n):
        th=(k*360/n+offset)%360
        base=int((th+22.5+1e-6)//90)*90%360
        al=th-base
        if al>180: al-=360
        if base==0: f,t=(8+r0,y0,8-half),(8+r1,y1,8+half)
        elif base==90: f,t=(8-half,y0,8+r0),(8+half,y1,8+r1)
        elif base==180: f,t=(8-r1,y0,8-half),(8-r0,y1,8+half)
        else: f,t=(8-half,y0,8-r1),(8+half,y1,8-r0)
        out.append(E(f"{name}_{k}",f,t,tx,rot=("y",al,(8,(y0+y1)/2,8)) if abs(al)>1e-6 else None))
    return out
def oct_(n,r,y0,y1,tx,**kw):
    return [E(n,(8-r,y0,8-r),(8+r,y1,8+r),tx,**kw),E(n+"_45",(8-r+.3,y0+.05,8-r+.3),(8+r-.3,y1-.05,8+r-.3),tx,rot=("y",45,(8,(y0+y1)/2,8)),**kw)]
pipe=[E("pipe",(-8,6,6),(24,10,10),"iron_dark")]
shaft=[E("shaft",(-8,6,6),(24,10,10),"wood_axle")]
Y=16
def needle(y, frac):
    # the needle sweeps 270 degrees; java_block turns only in 22.5 steps, so snap
    ang=135-270*frac; ang=round(ang/22.5)*22.5
    a=max(-45,min(45,((ang+45)%90)-45)); base=ang-a
    L=6.5
    out=[]
    # draw along -z then rotate by `base` multiples of 90 via coordinates
    def rot90(x,z,k):
        for _ in range(int(k)%4): x,z=16-z,x
        return x,z
    k=int(round(base/90))%4
    f=(7.25,y,8-L); t=(8.75,y+0.8,9)
    fx,fz=rot90(f[0],f[2],-k%4); tx_,tz=rot90(t[0],t[2],-k%4)
    lo=(min(fx,tx_),y,min(fz,tz)); hi=(max(fx,tx_),y+0.7,max(fz,tz))
    out.append(E("needle",lo,hi,"trim",rot=("y",a,(8,y,8)) if a else None))
    out.append(E("hub",(7,y,7),(9,y+1,9),"brass"))
    return out
def dial(frac, y=Y):
    return (oct_("back",6.8,y,y+1,"trim")+[E("face",(2,y+1,2),(14,y+1.6,14),"cream",up="zones"),
            E("face_45",(2.3,y+1,2.3),(13.7,y+1.55,13.7),"cream",rot=("y",45,(8,y+1.3,8)))]+
            around("bezel",5.9,7.2,2.9,y+1,y+2.6,"brass",8,22.5)+needle(y+1.8,frac))
clamp=[E("clamp",(5,5,5.5),(11,11,10.5),"brass_rivets",skip=("east","west")),E("stem",(7,11,7),(9,Y+0.5,9),"steel")]
lamp=lambda on: [E("lamp_post",(12.5,Y+1,12.5),(14,Y+5,14),"brass"),E("lamp",(12,Y+5,12),(14.5,Y+7,14.5),"lamp_on" if on else "lamp_off")]
def column(frac, Y=Y):
    h=1.5+12*frac
    return [E("foot",(4.5,Y,4.5),(11.5,Y+1.5,11.5),"brass_rivets"),E("cap",(4.5,Y+13.5,4.5),(11.5,Y+15,11.5),"brass_rivets"),
            E("glass",(6.2,Y+1.5,6.2),(9.8,Y+13.5,9.8),"cream"),E("fluid",(6,Y+1.5,6),(10,Y+h,10),"hot",up="hot"),
            E("rod_a",(5,Y+1.5,5),(6,Y+13.5,6),"brass"),E("rod_b",(10,Y+1.5,10),(11,Y+13.5,11),"brass"),
            E("redline",(5.7,Y+11,5.7),(10.3,Y+11.4,10.3),"trim",skip=("up","down"))]
def flag(frac, Y=Y):
    # a semaphore arm on a post: horizontal = idle, up = limit; snapped to 22.5
    ang=round(-90*frac/22.5)*22.5
    return [E("post",(7,Y,7),(9,Y+10,9),"brass_rivets"),E("plate",(5,Y+6,6.5),(11,Y+12,7),"zones",north="zones"),
            E("arm",(8,Y+9,6),(15,Y+10.5,6.5),"hot",rot=("z",max(-45,ang),(8,Y+9.75,6.25))),E("pivot",(7.25,Y+9,5.5),(8.75,Y+10.5,6),"brass")]
roller=[E("roller",(6.5,10,6),(9.5,11.5,10),"brass"),E("fork",(6,11,5.5),(10,13,10.5),"brass_rivets"),E("stem",(7,13,7),(9,Y+0.5,9),"steel")]
collar=[E("collar",(4.5,4.5,3),(11.5,11.5,13),"brass_rivets",skip=("east","west")),E("gearbox",(5.5,11.5,5.5),(10.5,Y+0.5,10.5),"brass")]
mocks={}
for v,fr in (("low",0.25),("high",0.9)):
    mocks[f"A_dial_{v}"]=pipe+clamp+dial(fr)
    mocks[f"B_column_{v}"]=pipe+clamp+column(fr)
    mocks[f"C_flag_{v}"]=pipe+clamp+flag(fr)
    mocks[f"D_dial_lamp_{v}"]=pipe+clamp+dial(fr)+lamp(fr>0.8)
    mocks[f"TA_dial_{v}"]=shaft+roller+dial(fr)
    mocks[f"TB_column_{v}"]=shaft+collar+column(fr)
specs=[]
for name,els in mocks.items():
    used=sorted({k for e in els for k in e["faces"].values()})
    specs.append({"out":name,"parent":None,"particle":used[0],"textures":{k:TX[k] for k in used},"elements":els,"bbmodel":f"{OUT}/{name}.bbmodel","model":f"{OUT}/{name}.json"})
json.dump({"style":"mock","specs":specs},open(f'{OUT}/spec.json','w'),indent=1)
print(len(specs))
