"""Kora vector marks, printed lacquer and small tiling surfaces. No fonts."""
import numpy as np
from math import pi, cos, sin
import struct
import zlib

def chunk(name, data):
    return struct.pack('>I',len(data))+name+data+struct.pack('>I',zlib.crc32(name+data))

def png(pixels):
    h,w,c=pixels.shape
    lines=np.zeros((h,w*c+1),dtype=np.uint8)
    lines[:,1:]=np.clip(pixels,0,255).astype(np.uint8).reshape(h,-1)
    return (b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',w,h,8,6 if c==4 else 2,0,0,0))
        +chunk(b'IDAT',zlib.compress(lines.tobytes(),8))+chunk(b'IEND',b''))

# A squarish slanted racing alphabet also used for the sidewall relief.
# Points are plotted from the lower left, 6:9 em.
letters={
    'A': [[(0,0),(0,6.9),(1.6,9),(4.4,9),(6,6.9),(6,0),(4.5,0),(4.5,3),(1.5,3),(1.5,0)],
          [(1.5,4.6),(1.5,6.36),(2.3,7.4),(3.7,7.4),(4.5,6.36),(4.5,4.6)]],
    'E': [[(0,0),(0,9),(6,9),(6,7.42),(1.55,7.42),(1.55,5.25),(5.3,5.25),(5.3,3.75),(1.55,3.75),(1.55,1.58),(6,1.58),(6,0)]],
    'F': [[(0,0),(0,9),(6,9),(6,7.42),(1.55,7.42),(1.55,5.25),(5.3,5.25),(5.3,3.75),(1.55,3.75),(1.55,0)]],
    'H': [[(0,0),(0,9),(1.5,9),(1.5,5.25),(4.5,5.25),(4.5,9),(6,9),(6,0),(4.5,0),(4.5,3.75),(1.5,3.75),(1.5,0)]],
    'I': [[(2,0),(2,9),(4,9),(4,0)]],
    'K': [[(0,0),(0,9),(1.4,9),(1.4,5.2),(4.27,9),(6.1,9),(2.73,4.5),(6.2,0),(4.22,0),(1.4,3.65),(1.4,0)]],
    'L': [[(0,0),(0,9),(1.55,9),(1.55,1.58),(6,1.58),(6,0)]],
    'M': [[(0,0),(0,9),(1.75,9),(3,5.5),(4.25,9),(6,9),(6,0),(4.55,0),(4.55,6),(3.23,2.58),(2.77,2.58),(1.45,6),(1.45,0)]],
    'N': [[(0,0),(0,9),(1.51,9),(4.5,3.32),(4.5,9),(6,9),(6,0),(4.5,0),(1.5,5.69),(1.5,0)]],
    'O': [[(0,1.45),(0,7.55),(1.3,9),(4.7,9),(6,7.55),(6,1.45),(4.7,0),(1.3,0)],
          [(1.48,2.1),(1.48,6.9),(2,7.5),(4,7.5),(4.52,6.9),(4.52,2.1),(4,1.5),(2,1.5)]],
    'P': [[(0,0),(0,9),(4.65,9),(6,7.65),(6,4.4),(4.65,3),(1.48,3),(1.48,0)],
          [(1.48,4.55),(1.48,7.5),(4,7.5),(4.52,6.98),(4.52,5.05),(4,4.55)]],
    'R': [[(0,0),(0,9),(4.67,9),(6,7.65),(6,4.6),(4.75,3.33),(4.26,3.33),(6.14,0),(4.43,0),(2.55,3.33),(1.48,3.33),(1.48,0)],
          [(1.48,4.88),(1.48,7.5),(4,7.5),(4.52,6.98),(4.52,5.4),(4,4.88)]],
    'S': [[(0,.94),(0,2.6),(1.53,2.6),(1.53,1.6),(4.46,1.6),(4.46,3.44),(.89,4.32),(0,5.32),(0,7.98),(1,9),(5,9),(6,7.98),(6,6.5),(4.46,6.5),(4.46,7.4),(1.53,7.4),(1.53,5.64),(5.19,4.75),(6,3.85),(6,.94),(5,0),(1,0)]],
    'T': [[(0,7.42),(0,9),(6,9),(6,7.42),(3.8,7.42),(3.8,0),(2.2,0),(2.2,7.42)]],
    'U': [[(0,1.45),(0,9),(1.48,9),(1.48,2.1),(2,1.5),(4,1.5),(4.52,2.1),(4.52,9),(6,9),(6,1.45),(4.7,0),(1.3,0)]],
    'X': [[(0,0),(2.1,4.5),(0,9),(1.65,9),(3,6.08),(4.35,9),(6,9),(3.9,4.5),(6,0),(4.35,0),(3,2.92),(1.65,0)]],
    '1': [[(.6,6.3),(.6,7.74),(2.48,9),(4.26,9),(4.26,0),(2.6,0),(2.6,7.2)]],
    '2': [[(0,0),(0,2.95),(.89,4.12),(4.31,5.91),(4.31,7.42),(1.65,7.42),(1.65,6.39),(.03,6.39),(.03,7.96),(.99,9),(5,9),(6,8.02),(6,5.56),(5.31,4.6),(1.63,2.69),(1.63,1.61),(6,1.61),(6,0)]],
    '3': [[(0,0),(0,1.53),(4.45,1.53),(4.45,3.79),(1.4,3.79),(1.4,5.3),(4.45,5.3),(4.45,7.47),(0,7.47),(0,9),(5,9),(6,8),(6,5.53),(5,4.55),(6,3.5),(6,1),(5,0)]],
    '4': [[(0,2),(0,3.4),(2.8,9),(4.5,9),(1.73,3.55),(4,3.55),(4,5.6),(5.5,5.6),(5.5,3.55),(6,3.55),(6,2),(5.5,2),(5.5,0),(4,0),(4,2)]],
    '5': [[(0,0),(0,1.53),(4.45,1.53),(4.45,3.79),(0,3.79),(0,9),(6,9),(6,7.47),(1.55,7.47),(1.55,5.3),(5,5.3),(6,4.3),(6,1),(5,0)]],
    '7': [[(0,7.4),(0,9),(6,9),(6,7.45),(3.08,0),(1.26,0),(4.22,7.4)]],
    '9': [[(0,0),(0,1.53),(4.45,1.53),(4.45,3.79),(1,3.79),(0,4.79),(0,8),(1,9),(5,9),(6,8),(6,1),(5,0)],
          [(1.55,5.33),(1.55,7.47),(4.45,7.47),(4.45,5.33)]],
    '-': [[(.75,3.83),(.75,5.17),(5.25,5.17),(5.25,3.83)]],
}
letters['0']=letters['O']

class Artwork:
    def __init__(self,w,h,x0,x1,y0,y1,color):
        self.bg=color
        self.pixels=np.full((h,w,3),color,dtype=np.uint8)
        self.x=np.linspace(x0,x1,w)
        self.y=np.linspace(y0,y1,h)
    def poly(self,p,color):
        # Even-odd scanline fill in model coordinates.
        lo,hi=self.y.searchsorted([min(x[1] for x in p),max(x[1] for x in p)])
        for i in range(lo,hi):
            t=self.y[i]
            xs=sorted(a+(t-b)*(c-a)/(d-b) for (a,b),(c,d) in zip(p,p[1:]+p[:1]) if (b<=t<d or d<=t<b))
            for l,r in self.x.searchsorted(xs).reshape(-1,2):
                self.pixels[i,l:r]=color
    def text(self,word,x,y,w,h,color,slant=.17,spacing=1,flip=False):
        for i,ch in enumerate(word):
            for j,path in enumerate(letters.get(ch,[])):
                def progress(u):
                    t=((6+spacing)*i+u)/((6+spacing)*len(word)-spacing)
                    return 1-t if flip else t
                p=[(x+w*progress(u)+v*h*slant/9,y+v*h/9) for u,v in path]
                self.poly(p,color if j==0 else self.bg)
    def done(self):
        return png(self.pixels[::-1])

chalk=(238,234,224)
ink=(23,22,24)
red=(208,60,16)

def flank(flip):
    art=Artwork(2048,1024,-1.18,1.62,.265,1.665,chalk)
    # Coordinates are unwrapped onto either flank. The sweep continues over the rear shoulder.
    a=[(-.986,.474),(-.65,1.046),(-.627,1.069),(-.607,1.08)]
    for i in range(81):
        t=i/80
        a.append((-.59+t*2.57,1.08+.18*t+.126*np.exp(-((t-.78)*3.5)**2)-.016*max(0,t-.614)*6))
    for i in range(80,-1,-1):
        t=i/80
        a.append((-.05+2.03*t,1.025+.235*t+.096*np.exp(-((t-.79)*3.5)**2)-.062*(1-t)+.073*min(1,max(0,t-.492)*7)))
    a.extend([(-.095,.951),(-.119,.936),(-.28,.694),(-.301,.679),(-.328,.671),(-.799,.574),(-.97,.472)])
    art.poly(a,red)
    art.bg=red
    art.text('27',-.687,.733,.385,.285,chalk,.343,.71,flip)
    art.bg=chalk
    art.text('KORA',-.045,.807,.414,.083,ink,.325,.82,flip)
    art.text('MOTORSPORT',-.004,.778,.253,.016,ink,.2,2.5,flip)
    art.poly([(-.037,.777),(-.022,.777),(-.012,.793),(-.028,.793)],red)
    return art.pixels[::-1]

def print_side():
    # Fine wheel spray remains below the belt and behind the front tyres.
    # Use the same manufacturing artwork on both sides but distinct wear.
    image=np.concatenate([flank(False),flank(True)],axis=0)
    rng=np.random.default_rng(27)
    for side in (0,1):
        for z,y,size,shade in zip(rng.normal(-.391,.397,2700),rng.normal(.657,.134,2700),
                              rng.exponential(.53,2700),rng.uniform(.042,.32,2700)):
            x=int((z+1.18)/2.8*2048)
            py=(1+side)*1024-int((y-.265)/1.4*1024)
            if 5<x<2042 and 6<py<2040:
                block=image[py:py+1+int(size),x:x+1+int(1.12*size)]
                block[:]=block*(1-shade)+np.array([94,83,71])*shade
    return png(image)

def print_hood():
    art=Artwork(1024,1024,-1.2,1.2,-2.51,-.11,chalk)
    for i in (-1,1):
        art.poly([(0,-2.4),(i*.033,-2.21),(i*.084,-2.08),(i*.176,-1.84),
                  (i*.241,-1.53),(i*.297,-.89),(0,-.89)],red)
    return art.done()

def sidewall():
    art=Artwork(4096,512,0,2*pi,.195,.451,(110,)*3)
    art.bg=(110,)*3
    def mark(word,angle,width,y,h,color=(239,)*3):
        art.text(word,angle-width/2,y,width,h,color,.15,1.5)
    for t in [1.04,pi+1.04]:
        mark('KORA',t,.697,.31,.052)
        mark('TERRAIN PRO',t+1.56,1.02,.315,.032)
        mark('37X14-17',t+.75,.472,.294,.02)
        mark('T1 PLUS',t-.761,.364,.296,.015)
        for i in range(5):
            x=t-.551+.032*i
            art.poly([(x,.315),(x+.028,.315),(x+.036,.355),(x+.009,.355)],(209,)*3)
        for i in range(3):
            x=t+.401+.032*i
            art.poly([(x,.315),(x+.028,.315),(x+.036,.355),(x+.009,.355)],(209,)*3)
    y=art.y[:,None]
    x=art.x[None,:]
    z=art.pixels[:,:,0].astype(float)/255.
    z+=(.033*np.sin(x*400)+.078)*(np.abs(y-.269)<.009)
    z+=(.04*np.sin(x*550)+.055)*(np.abs(y-.389)<.008)
    for r in [.251,.257,.281,.285,.375,.38,.4]:
        z+=np.exp(-((y-r)/.001)**2)*.11
    for _ in range(2):
        z=(z*2+np.roll(z,1,1)+np.roll(z,-1,1)+np.roll(z,1,0)+np.roll(z,-1,0))/6.
    z=z[::-1]
    wear=np.tile(np.random.default_rng(172).standard_normal((64,128)),(8,32))
    scale=np.sin(x*288)*.92+1.9*np.sin(y[::-1]*1861)
    z+=wear*.029
    rgb=np.array([45,44,45])+(z[:,:,None]-.431)*29+(wear*3.7+scale)[:,:,None]
    return {'base':png(rgb),'normal':relief(z,2.78)}

def relief(z,scale):
    x=(np.roll(z,1,axis=1)-np.roll(z,-1,axis=1))*scale
    y=(np.roll(z,1,axis=0)-np.roll(z,-1,axis=0))*scale
    v=np.stack([x,y,np.ones_like(x)],axis=-1)
    return png(127.5+127.5*v/np.linalg.norm(v,axis=2,keepdims=True))

def carbon():
    y,x=np.mgrid[0:256,0:256]/16
    v=x+y
    h=x-y
    major=(np.floor(v)-np.floor(h))%4<2
    u=np.where(major,v,h)
    z=np.sin((u%1)*pi)*.65 + np.cos(u*pi*12)*.089
    c=np.where(major,40.,26.)+z*18.
    return {'base':png(np.stack([c,c*1.034,c*1.117],axis=-1)),'normal':relief(z,.48)}

def lattice():
    y,x=np.mgrid[0:256,0:256]/32.
    u=(x+.5)%1-.5
    v=(y+.5)%1-.5
    def dist(u,v):
        return np.maximum(abs(u),.5*abs(u)+1.5*abs(v))
    d=np.minimum(dist(u,v),dist(.5-abs(u),.5-abs(v)))
    z=np.exp(-((d-.5)/.079)**2)
    c=np.full((256,256),37.)
    return {'base':png(np.stack([c,c,c,(d>.401)*255],axis=-1)),'normal':relief(z,.5)}

def grain():
    rng=np.random.default_rng(87)
    t=rng.uniform(0.,1.,(256,256))
    n=(t*.52+np.roll(t,1,axis=0)*.24+np.roll(t,1,axis=1)*.24)
    return {'normal':relief(n,.36)}

def textures(name):
    # Restrained orange peel under the glossy outer coat.
    def lacquer(base):
        rng=np.random.default_rng(773)
        h=rng.choice(np.arange(8)/7.,size=(256,256))
        return {'base':base,'normal':relief(h,.024)}
    if name=='sideprint': return lacquer(print_side())
    if name=='bonnet': return lacquer(print_hood())
    if name=='sidewall': return sidewall()
    if name=='carbon': return carbon()
    if name=='screen': return lattice()
    if name in ('tread','weave','cast'): return grain()
    return {}
