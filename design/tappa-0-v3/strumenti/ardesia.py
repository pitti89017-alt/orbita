# Ardesia a spacco: rumore frattale ripetibile, tagliato a strati come la pietra vera. Produce colore e rilievo.
import numpy as np, sys
from PIL import Image
N=1024; rng=np.random.default_rng(11)
fx=np.fft.fftfreq(N)[:,None]*N; fy=np.fft.fftfreq(N)[None,:]*N
def rum(esp, basso=1, sx=1., sy=1., alto=1e9):
    f=np.sqrt((fx*sx)**2+(fy*sy)**2); a=np.where((f>=basso)&(f<alto),np.maximum(f,1e-6)**-esp,0)
    z=np.fft.ifft2(np.fft.fft2(rng.standard_normal((N,N)))*a).real; z-=z.mean(); return z/z.std()
def strati(h,k,morb):
    t=h*k; b=np.floor(t); r=t-b; return (b+np.clip((r-(1-morb))/morb,0,1)**1.5)/k
grosso=rum(1.75,2,.75,1.35); piega=rum(1.5,5)
h=strati(grosso+.22*piega,2.6,.10)*.62+strati(grosso*.8+.5*piega,7,.22)*.30
h+=rum(1.25,14)*.030+rum(.75,60)*.013
h=(h-h.min())/(h.max()-h.min())
gy,gx=np.gradient(np.pad(h,1,mode='wrap')); gx=gx[1:-1,1:-1]*N; gy=gy[1:-1,1:-1]*N
f=.055; n=np.dstack([-gx*f,gy*f,np.ones_like(h)]); n/=np.linalg.norm(n,axis=2,keepdims=True)
Image.fromarray(((n*.5+.5)*255).astype('uint8')).save(sys.argv[1]+'/rilievo.jpg',quality=84)
c=.46+.20*(h-.5)+.045*rum(1.6,2)+.030*rum(.6,40); c=np.clip(c,.05,.95)
freddo=rum(1.8,1)*.004
Image.fromarray((np.dstack([c-freddo,c,c+freddo+.008]).clip(0,1)*255).astype('uint8')).save(sys.argv[1]+'/pietra.jpg',quality=82)
# anteprima illuminata di lato
L=np.array([-.55,.5,.62]);L/=np.linalg.norm(L); s=np.clip((n*L).sum(2),0,1); v=c*.28*s*1.6+np.clip((n*np.array([-.3,.3,.9])/np.linalg.norm([.3,.3,.9])).sum(2),0,1)**60*.10
Image.fromarray((np.clip(v,0,1)**(1/1.6)*255).astype('uint8')).resize((900,900)).save(sys.argv[1]+'/anteprima.png')
