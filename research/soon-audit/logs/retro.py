# Were small earthquakes added after the fact just before large ones?
# Compare small earthquakes per M4.8+ in places that later had a large
# earthquake: the day(s) before it against the same place at other times.
import csv,math,datetime as D,bisect,random
R=6371.
import os; os.chdir('.')
def load(p):
    o=[]
    for r in csv.DictReader(open(p,encoding='utf-8')):
        if r['time'][:4]>='2014': continue
        t=(D.datetime.strptime(r['time'],'%Y-%m-%dT%H:%M:%S.%fZ')-D.datetime(1970,1,1)).total_seconds()/86400
        la,lo=math.radians(float(r['latitude'])),math.radians(float(r['longitude']))
        o.append((t,math.cos(la)*math.cos(lo),math.cos(la)*math.sin(lo),math.sin(la),float(r['mag']),r['id']))
    return o
big=load('data/history.csv'); small=load('.cache/soon/small.csv')
al=sorted(big+small); t=[e[0] for e in al]
d0=(D.date(2000,1,1)-D.date(1970,1,1)).days
main=[e for e in big if e[4]>=6.5 and e[0]>=d0]
# keep mainshocks: no larger or equal within 100 km in the 30 days before
def near(e,a,b,km):
    c=math.cos(km/R)
    return [x for x in al[bisect.bisect_left(t,a):bisect.bisect_left(t,b)] if x[1]*e[1]+x[2]*e[2]+x[3]*e[3]>c]
rows={}
n=0
for e in main:
    prior=near(e,e[0]-60,e[0]-1e-9,150)
    if any(x[4]>=6. for x in prior): continue
    n+=1
    for name,a,b in (('0-1 h',1/24,0),('1-6 h',.25,1/24),('6-24 h',1,.25),('1-3 d',3,1),('3-10 d',10,3),('10-30 d',30,10),('1-3 yr',1095,365)):
        k=near(e,e[0]-a,e[0]-b-1e-9,100)
        r=rows.setdefault(name,[0,0,0,0,0]); 
        r[0]+=sum(x[4]<4.45 for x in k); r[1]+=sum(4.45<=x[4]<4.75 for x in k); r[2]+=sum(x[4]>=4.75 for x in k); r[3]+=sum(x[4]>=4.95 for x in k); r[4]=a-b
print('M6.5+ mainshocks with no M6+ within 150 km in 60 days before:',n)
print('window before | M4.0-4.4  M4.5-4.7  M4.8+  M5+ | per day per place | small per M4.8+')
for k,r in rows.items(): print('%8s | %6d %6d %6d %6d | %.4f %.4f | %.2f'%(k,r[0],r[1],r[2],r[3],(r[0]+r[1])/r[4]/n,r[2]/r[4]/n,(r[0]+r[1])/max(r[2],1)))
