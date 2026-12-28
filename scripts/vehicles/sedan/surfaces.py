"""Regent's trim palette, all maps drawn locally. No reference photos in the export."""
from layout import *
from paint import finishes,rgb
from graphics import png,relief,Artwork,letters,textures
from functools import lru_cache

finishes.update({
    'sterling':('bdbdc4',.617,.247,'clear'),
    'jamb':('afb3bf',.53,.317),
    'silverglass':('bbc0c2',.817,.332),
    'canopy':('b1c3c9',0.,.069,'glass','sheet'),
    'heated':('abb8bb',0.,.069,'glass','sheet'),
    'lens':('e2e7e9',.0,.041,'glass','sheet'),
    'satin':('969ba3',.77,.367),
    'bright':('d8dbde',.98,.132),
    'chrome':('e2e1df',.93,.196),
    'smoke':('3d4046',.85,.18),
    'anodized':('181a1e',.55,.335),
    'frame':('212124',.62,.364),
    'seal':('17171a',.016,.627),
    'insulator':('242425',.04,.79),
    'acetal':('191a1c',.04,.34),
    'tyre':('202023',.015,.662),
    'ridge':('252526',.018,.714),
    'touring':('ffffff',.025,.704),
    'cold':('353534',.031,.453),
    'bay':('202022',.044,.48),
    'cover':('333337',.057,.43),
    'foam':('2e2e30',.045,.818),
    'faded':('d3b384',.52,.338),
    'zinc':('bbbab5',.865,.317),
    'lead':('48484c',.59,.299),
    'matt':('45403d',.035,.463),
    'dash':('3f3b39',.03,.54),
    'nappa':('ffffff',.038,.46),
    'welt':('73655c',.023,.65),
    'vinyl':('ad9981',.048,.554),
    'cream':('d4c4ad',.011,.62),
    'oat':('ffffff',.014,.78),
    'piping':('9e8872',.012,.57),
    'thread':('d1bca2',.013,.75),
    'denim':('71614f',.021,.82),
    'carpet':('716354',.02,.957),
    'flock':('29282b',.015,.947),
    'burr':('ffffff',.13,.212,'clear'),
    'front':('ffffff',.24,.38),
    'gauges':('ffffff',.026,.488),
    'plate':('ffffff',.37,.315),
    'raised':('242329',.11,.416),
    'milky':('f3edd8',.018,.341),
    'frost':('d6d9de',.41,.23),
    'dial':('f7f6e9',.04,.45),
    'blue':('2e7ebc',.15,.33),
    'needle':('fb4217',.15,.266),
    'amber':('e07a0b',.425,.218,'clear'),
    'blinker':('f16904',.344,.211,'clear'),
    'crimson':('a60816',.251,.18,'clear'),
    'stop':('c70919',.26,.178,(.956,.002,.002)),
    'back-up':('ced1d2',.418,.194,(.935,.944,1.)),
    'optic':('eff2f3',.583,.17,'clear'),
    'prism':('ffffff',.499,.173,'clear'),
    'reflector':('ffffff',.728,.121,'clear'),
    'signal':('ffffff',.55,.147,'clear'),
})
# Masters for the raised die letters, instrument graphics and tyre sidewalls.
letters.update({
  '6': [[(5.8,8),(5.8,6.6),(4.52,6.6),(4.52,7.4),(1.55,7.4),(1.55,5.34),(5,5.34),(6,4.25),(6,1.2),(5,0),(1,0),(0,1.15),(0,7.9),(1.1,9),(4.76,9)],
        [(1.55,3.82),(4.55,3.82),(4.55,1.51),(1.55,1.51)]],
  '8': [[(0,1.15),(0,3.75),(.75,4.5),(0,5.24),(0,7.84),(1.1,9),(4.9,9),(6,7.84),(6,5.24),(5.25,4.5),(6,3.75),(6,1.15),(4.9,0),(1.1,0)],
        [(1.52,5.165),(4.48,5.165),(4.48,7.56),(1.52,7.56)],
        [(1.52,1.44),(4.48,1.44),(4.48,3.835),(1.52,3.835)]],
  'D': [[(0,0),(0,9),(4.5,9),(6,7.54),(6,1.46),(4.5,0)],[(1.55,1.54),(3.8,1.54),(4.45,2.1),(4.45,6.9),(3.8,7.46),(1.55,7.46)]],
  'G': [[(0,1.2),(0,7.8),(1.2,9),(4.85,9),(6,7.8),(6,6.64),(4.4,6.64),(4.4,7.43),(1.55,7.43),(1.55,1.57),(4.45,1.57),(4.45,3.59),(3,3.59),(3,5.1),(6,5.1),(6,1.1),(4.9,0),(1.2,0)]],
  'B': [[(0,0),(0,9),(4.8,9),(6,7.8),(6,5.3),(5.28,4.55),(6,3.8),(6,1.18),(4.8,0)],
        [(1.52,5.165),(4.48,5.165),(4.48,7.56),(1.52,7.56)],
        [(1.52,1.44),(4.48,1.44),(4.48,3.835),(1.52,3.835)]],
  'C': [[(0,1.16),(0,7.88),(1.12,9),(4.84,9),(6,7.78),(6,6.27),(4.5,6.27),(4.5,7.39),(1.55,7.39),(1.55,1.61),(4.5,1.61),(4.5,2.73),(6,2.73),(6,1.2),(4.8,0),(1.14,0)]],
  'V': [[(0,9),(1.6,9),(3,2.2),(4.4,9),(6,9),(4.1,0),(1.9,0)]],
  'Y': [[(0,9),(1.6,9),(3,5.2),(4.4,9),(6,9),(3.8,3.8),(3.8,0),(2.2,0),(2.2,3.8)]],
  '/': [[(0,0),(4.8,9),(6,9),(1.2,0)]],
  '.': [[(2,0),(4,0),(4,2),(2,2)]],
})

def license_map():
    a=Artwork(768,384,-.152,.152,-.076,.076,(232,230,226))
    # Half-round tips and softened counter openings in the stamped metal.
    for k,char in enumerate('6DD468'):
        for j,path in enumerate(letters[char]):
            r=.54 if char=='4' else .98
            a.poly([(-.1285+.0439*k+.0063*x,-.0435+.0097*y)
                    for x,y in rounded(path,r,6)],a.bg if j else (14,14,17))
    return {'base':a.done(),'normal':relief((a.pixels[::-1,:,0]<85).astype(float),.68)}

def touring():
    a=Artwork(2048,256,0,1,0,1,(35,35,39))
    for i in range(138):
        u=i/138
        a.poly([(u,.48),(u+.002,.48),(u+.009,.83),(u+.007,.83)],(37,37,40))
    for i,(text,x,w)in enumerate([('REGENT',.025,.138),('225/65 R18',.193,.146),('105 T',.367,.069),
        ('TOURING',.513,.158),('M / S',.704,.069),('RADIAL TUBELESS',.79,.186)]):
        a.text(text,x,.363,w,.305 if i%3==0 else .166,(43,43,47),slant=.048,spacing=1.5)
    a.text('DOT 01 LX 2001',.206,.235,.093,.096,(44,44,48),slant=0)
    a.text('STEEL BELTED',.842,.235,.091,.096,(43,43,47),slant=0)
    z=a.pixels[::-1,:,0].astype(float)
    return {'base':a.done(),'normal':relief(z,.028)}

def fabric(rng):
    y,x=np.mgrid[0:512,0:512]
    v=np.sin(pi*x/4)*np.sin(pi*y/4)
    h=np.cos(pi*y/2)*np.sin(pi*x/4)
    p=rng.normal(0,.45,v.shape)
    z=.5*v+.22*h+p
    c=np.array([174,156,134])+z[:,:,None]*28.
    return {'base':png(c),'normal':relief(z,.282)}

def wood(rng):
    y,x=np.mgrid[0:256,0:1024]
    u=x*tau/1024
    v=y*tau/256
    grain=3*np.sin(v*3+u*4)+np.cos(u*5-v*2)+np.sin(v*5+2*np.sin(u*4))
    w=v*8+grain+.22*np.cos(v*7+u*6)
    z=np.cos(w)+.45*np.cos(5*w+u)+.21*np.sin(4*v+u*6)+rng.normal(0,.34,w.shape)
    c=np.array([119,69,40])+z[:,:,None]*[21,13,9]
    return {'base':png(c),'normal':relief(z,.014)}

def prism():
    y,x=np.mgrid[0:128,0:128]/16
    p=((x%1)-.5)**2+((y%1)-.5)**2
    v=(1.-p**.5)
    rgb=np.stack([v*85+161,v*85+161,v*85+164],axis=-1)
    return {'base':png(rgb),'normal':relief(v,3.5)}

def grain(key,rng):
    # Tile a pressed-grain pattern. Distance to the next closest cell gives
    # the narrow trough at its edge. A slight warp breaks up the regularity.
    rim=key=='nappa'
    n=384 if rim else 256
    y,x=np.mgrid[0:n,0:n]/n
    a,b=(49,39) if rim else (64,52)
    u=x*a+.15*np.sin(y*19*tau)+.08*np.cos(tau*(27*y+x*21))
    v=y*b+.19*np.sin(x*16*tau)+.078*np.sin(tau*(28*y-26*x))
    s,t=np.floor(u).astype(int),np.floor(v).astype(int)
    sites=rng.uniform(.018,.982,(a,b,2))
    first=np.full_like(x,100.)
    second=first.copy()
    for i in (-1,0,1):
        for j in (-1,0,1):
            tx,ty=sites[(s+i)%a,(t+j)%b].transpose(2,0,1)
            d=(s+i+tx-u)**2+(t+j+ty-v)**2
            second=np.minimum(second,np.maximum(first,d))
            first=np.minimum(first,d)
    crest=1-np.exp(-np.maximum(0,second-first)*6.2)
    pores=rng.normal(0,1,(n,n))
    out={'normal':relief(.53*crest-.22*first+.176*pores,.48 if rim else .40)}
    if rim:
        shade=1.+.16*(crest-.68)+.072*pores
        out['base']=png(shade[:,:,None]*[63,59,57])
    return out

@lru_cache(None)
def maps(key):
    rng=np.random.default_rng(20010316)
    if key in ('nappa','dash','vinyl'):return grain(key,rng)
    if key=='heated':
        # Printed heater lines below a millimetre wide. Use a UV print so
        # the mip chain samples their coverage even on a distant window.
        film=np.full((1024,128,3),255.,float)
        for v in sample(.144,.877,14):
            y=round(v*1024)
            film[y:y+2,:]=[125,94,76]
        film[:,3:4]=[177,118,87]
        film[:,-4:-3]=[177,118,87]
        return {'base':png(film)}
    if key=='plate':return license_map()
    if key=='touring':return touring()
    if key=='oat':return fabric(rng)
    if key=='burr':return wood(rng)
    if key=='prism':return prism()
    if key in ('reflector','signal'):
        y,x=np.mgrid[0:256,0:512]
        y,x=y/256.,x/512.
        if key=='signal':
            # Narrow clear ribs over a tinted wraparound turn signal.
            u=(x*68)%1.-.5
            v=(y*10)%1.-.5
            h=(1.-u*u*1.47)*(1.-.55*v*v)
            r=np.hypot((x-.686)*2.72,y-.51)
            gain=.658+.322*h**3+.054*np.cos(162*r)-.194*np.abs(v)**.7
            gain+=.119*np.cos(y*tau)+.084*np.sin(16*tau*x)
            c=[255,117,3]
        else:
            # Silvered flutes sharpen toward the stamped outside edge.
            d=x-.5
            row=y-.5
            u=x*12+np.cos(3*pi*row)*d*.424
            f=(u%1.)-.5
            h=1-f*f*2.2+.29*np.cos(5.2*pi*row)
            h+=.039*np.cos(tau*u*4)+.029*np.cos(tau*(u*.4+row*19))
            gain=.805+.135*np.cos(tau*u)+.198*np.sin(4*tau*row+2*d)
            gain-=.313*np.exp(-row**2*79)*np.abs(np.cos(3.2*pi*d))
            gain+=.133*np.sin(2*tau*u+.29)*np.sin(4*tau*row)
            gain+=rng.normal(0,.032,h.shape)
            c=[251,251,253]
        return {'normal':relief(h,1.42),'base':png(gain[:,:,None]*c)}
    if key in ('stop','back-up','blinker'):
        y,x=np.mgrid[0:256,0:256]/256
        amber=key=='blinker'
        factor=12
        v=(x*factor)%1.-.5
        u=(y*(9 if amber else 6))%1.-.5
        wave=(v*v+.6*u*u)*np.cos(x*tau*4)
        h=(1.-(v*v+u*u*.7))**2+wave*.17
        # Reflector facets and diffuser ribs show even with power off.
        band=np.clip(.82+wave*.64+.101*np.sin(v*7)+.124*np.cos(u*11),.48,1.)
        t={'normal':relief(h,1.68),'base':png(np.repeat((255*band)[:,:,None],3,axis=2))}
        if key in ('stop','back-up'):
            # Local UV axes run up the lamp (x) and around its flank (y).
            # Let the filament image fall away towards the rubber seat.
            # Preserve the ribs in emission as well as the unlit lens.
            dx=x-(.365 if key=='stop' else .5)
            dy=y-.39
            d=(dx*(2.18 if key=='stop' else 1.43))**2+(dy*2.1)**2
            bulb=.18+.52*np.exp(-1.54*d)+.3*np.exp(-14.*d)
            ribs=.73+.152*np.cos(tau*29*y)+.118*np.cos(tau*18*x)
            glints=.872+.128*np.sin(tau*(4*y-5*x))*np.cos(tau*6*x)
            mask=np.clip(bulb*ribs*glints,0.,1.)
            t['emission']=png(np.repeat((255*np.sqrt(mask))[:,:,None],3,axis=2))
        return t
    if key in ('gauges','front'):
        from console import art
        return art(key)
    if key in ('carpet','flock','foam','insulator','sterling','tyre','frame','cover','matt'):
        t=rng.normal(0,.41,(256,256))
        scale={'sterling':.017,'tyre':.16,'carpet':.6,'flock':.39,'foam':.37,'frame':.074,'cover':.126}.get(key,.127)
        return {'normal':relief(t,scale)}
    return textures(key)

def density():
    # Standardise cut caps and small upholstery panels against the surrounding
    # large charts. Leave calibrated graphics, transparent panes and UV trim
    # islands alone. Both the edit file and glTF use these same charts.
    target={'vinyl':7.,'dash':8.,'matt':9.,'carpet':4.,'insulator':6.,
        'frame':6.,'cover':6.,'foam':5.,'flock':5.,'oat':4.5}
    for source in parts.values():
        for (_,mat),chunks in source.items():
            if mat not in target:continue
            for i,(p,n,uv,f)in enumerate(chunks):
                if not len(f):continue
                a,b,c=np.asarray(p)[f].transpose(1,0,2)
                m,t,r=np.asarray(uv)[f].transpose(1,0,2)
                x,y=(t-m),(r-m)
                texel=np.sum(abs(x[:,0]*y[:,1]-x[:,1]*y[:,0]))
                area=np.linalg.norm(np.cross(b-a,c-a),axis=1).sum()
                if texel<1e-10 or area<1e-11:continue
                scale=min(12.,max(.05,target[mat]*(area/texel)**.5))
                chunks[i]=(p,n,np.asarray(uv)*scale,f)
