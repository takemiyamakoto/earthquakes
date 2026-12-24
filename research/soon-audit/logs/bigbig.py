# M5+ earthquakes listed twice in data/ itself, and small ones close behind or ahead of a target at wider limits
exec(open('dups.py').read().split("print('big',len(big)")[0])
import os
Y=lambda y:(D.datetime(y,1,1)-D.datetime(1970,1,1)).total_seconds()
print(len(big),len(small))
def pairs(A,B,dt,km,off=0):
    tb=[b[0]+off for b in B]; out=[]
    for a in A:
        i=bisect.bisect_left(tb,a[0]-dt); j=bisect.bisect_right(tb,a[0]+dt)
        out+= [(a,b,b[0]+off-a[0],dist(a,b)) for b in B[i:j] if b is not a and dist(a,b)<km]
    return out
for dt in (2,4,8,16,30):
    p=[x for x in pairs(big,big,dt,100) if x[0][4]<x[1][4] and x[0][3]>=4.95 and x[1][3]>=4.95 and x[0][0]>=Y(2000)]
    print('M5+ twice since 2000 within',dt,'s, 100 km:',len(p),[(a[4],a[3],b[4],b[3],round(s,1),round(d)) for a,b,s,d in p[:4]] if dt<=4 else '')
# a small one whose time is wrong by exactly a minute, an hour or a day?
five=[b for b in big if b[3]>=4.95 and b[0]>=Y(2000)]
for name,off in (('1 min',60),('10 min',600),('1 h',3600),('9 h',32400),('1 day',86400)):
    n=len(pairs(five,small,5,60,off)); c=[len(pairs(five,small,5,60,off+k)) for k in (17,31,-23,47)]
    m=len(pairs(five,small,5,60,-off)); print('small one',name,'before a target, within 5 s and 60 km:',n,' nearby offsets',c,' and after:',m)
