# Prints how many pixels of a uehr-probe PNG differ from examples/syphon_rows.rs's picture read upright
# (or mirrored, with a second argument). Usage: python3 -I exact.py <first.png> [mirror]
import sys, zlib, struct
def read(path):
    d=open(path,'rb').read(); i=8; idat=b''
    while i<len(d):
        n,t=struct.unpack('>I4s',d[i:i+8]); c=d[i+8:i+8+n]; i+=12+n
        if t==b'IHDR': w,h,bd,ct=struct.unpack('>IIBB',c[:10])
        elif t==b'IDAT': idat+=c
    bpp={6:4,2:3}[ct]; raw=zlib.decompress(idat); st=w*bpp; rows=[]; prev=bytearray(st); p=0
    for y in range(h):
        f=raw[p]; line=bytearray(raw[p+1:p+1+st]); p+=1+st
        for x in range(st):
            a=line[x-bpp] if x>=bpp else 0; b=prev[x]; c=prev[x-bpp] if x>=bpp else 0
            if f==1: line[x]=(line[x]+a)&255
            elif f==2: line[x]=(line[x]+b)&255
            elif f==3: line[x]=(line[x]+(a+b)//2)&255
            elif f==4:
                pa,pb,pc=abs(b-c),abs(a-c),abs(a+b-2*c); pr=a if pa<=pb and pa<=pc else (b if pb<=pc else c); line[x]=(line[x]+pr)&255
        rows.append(bytes(line)); prev=line
    return w,h,bpp,rows
w,h,bpp,rows = read(sys.argv[1]); mirror = len(sys.argv) > 2
bad = 0
for y in range(h):
    yy = h-1-y if mirror else y
    for x in range(w):
        want = (255,0,0,255) if yy < 32 else ((0,255,0,255) if yy >= h-32 else (x%256, yy%256, 128, 255))
        if tuple(rows[y][x*bpp:x*bpp+4]) != want: bad += 1
print(f"{sys.argv[1].split('/')[-2]}/{sys.argv[1].split('/')[-1]}: {w}x{h}, {bad} pixels differ from the picture {'mirrored' if mirror else 'upright'}")
