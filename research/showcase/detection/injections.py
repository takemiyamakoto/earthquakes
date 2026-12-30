"""Blinded waveform trials. Compare paired station masks on exactly the same trials."""
from itertools import product

import numpy as np
from scipy.signal import butter, sosfiltfilt

from labels import colocated_lag, m
from waveforms import SAMPLE, HZ, align, detector, coincide

MAGNITUDES=(4.,4.3,4.6,5.)
LEVELS=[(0.,0.)]+list(product((.5,1.,2.),MAGNITUDES))
FILTER=butter(4,(.8,3.),btype='bandpass',fs=HZ,output='sos')


def wavelets(n,distances,rng):
    """Band-limited P packets normalized to a peak two-second RMS at 1,000 km."""
    shape=(n,len(distances),1)
    t=SAMPLE-rng.uniform(-1.8,1.8,shape)
    f=rng.uniform(1.25,2.15,(n,1,1))
    pulse=np.exp(-.5*((t-1.)/.65)**2)*np.cos(2*np.pi*f*t+rng.uniform(-np.pi,np.pi,shape))
    pulse=sosfiltfilt(FILTER,pulse,axis=-1)
    _,_,peak=detector(pulse)
    geom=1000./np.asarray(distances)
    scatter=10.**rng.normal(0,.30,shape)
    return pulse*scatter*geom[None,:,None]/peak[:,:,None]


def blind(background,distances,scale,rng):
    """Generate a trial matrix and a key kept separate during detection."""
    n=len(background)
    mag=np.array([v*10.**(m-4.3) for v,m in LEVELS])
    signal=scale*wavelets(n,distances,rng)
    shuffled=rng.permutation(n*len(mag))
    trials=background[shuffled//len(mag)]+mag[shuffled%len(mag),None,None]*signal[shuffled//len(mag)]
    return trials,shuffled.argsort()


def observed(trials,sites,networks):
    """The detector sees waveforms and station identities only."""
    result=[]
    for chunk in np.array_split(trials,4):
        active=detector(chunk)[0]
        counts=[]
        for net in networks.values():
            idx=[i for i,s in enumerate(sites) if s in net]
            flag=coincide(active,idx)
            counts.append(np.full(len(chunk),-1) if flag is None else flag.astype(int))
        result.append(np.stack(counts,axis=-1))
    return np.concatenate(result)


def summarize(decisions,labels,networks):
    """Resample whole paired sequences. Unsupported conditions retain explicit denominators."""
    data=np.array(decisions,int)
    label,era,location,depth,hour,lag,background=zip(*labels,strict=True)
    keys,indices=np.unique(label,return_inverse=True)
    lookup=np.eye(len(keys),dtype=int)[indices]
    boot=np.random.default_rng(914119)
    masks={"all":np.ones(len(data),bool)}
    for name,vals,options in [('era',era,('early','late')), ('lat',location,(2,6)), ('depth',depth,(80,130)),
                              ('hour',hour,('night','day')), ('lag',lag,('day1','days2_7','later')),
                              ('background',background,('before','previous_day','after'))]:
        masks.update({name+'_'+str(v):np.array(vals)==v for v in options})
    for e,la,d in product(('early','late'),(2,6),(80,130)):
        masks[f'{e}_{la}_{d}']=(np.array(era)==e)&(np.array(location)==la)&(np.array(depth)==d)
    ref=list(networks).index("full")
    result={}
    for name,mask in masks.items():
        y=data[mask]
        groups=lookup[mask]
        groups=groups[:,groups.any(axis=0)]
        n=groups.shape[1]
        if not n:
            result[name]=dict(blocks=0,windows=0)
            continue
        if not np.array_equal(y>=0,np.broadcast_to(y[:,:1,:]>=0,y.shape)):
            raise ValueError('coverage changed between paired trials')
        count=groups.T@(y[:,0,:]>=0).astype(int)
        successes=np.einsum('ij,ikl->jkl',groups,np.maximum(y,0))
        draws=boot.integers(0,n,size=(1999,n))
        wins=successes[draws].sum(axis=1)
        tally=count[draws].sum(axis=1)[:,None,:]
        rate=np.divide(wins,tally,out=np.full(wins.shape,np.nan),where=tally>0)
        rows={}
        for i,key in enumerate(networks):
            total=int(count[:,i].sum())
            good=np.isfinite(rate[:,0,i])
            row=dict(supported=total,unsupported=len(y)-total,
                     independent_groups=int((count[:,i]>0).sum()),
                     recovered=successes[:,:,i].sum(axis=0).tolist(),
                     block_draws=int(good.sum()))
            if row['independent_groups']>=2:
                row['block_95']=np.round(np.percentile(rate[good,:,i],[2.5,97.5],axis=0).T,4).tolist()
            if i!=ref and np.array_equal(count[:,ref],count[:,i]) and row['independent_groups']>=2:
                paired=rate[good,:,ref]-rate[good,:,i]
                row["full_minus_mask_95"]=np.round(np.percentile(paired,[2.5,97.5],axis=0).T,4).tolist()
            rows[key]=row
        result[name]=dict(blocks=n,windows=len(y),networks=rows)
    return result


def inject(observations,networks,rows,scales):
    rng=np.random.default_rng(914117)
    reference=float(np.median(scales))
    if not reference>0.:
        raise ValueError('unavailable M4.3 scale')
    decisions=[]
    groups=[]
    times=[]
    for (label,shift),obs in observations.items():
        offsets=[-1000,-850,-700,-550,-400,-250,-100] + ([0] if shift else [180,270])
        for lat,depth in product((2,6),(80,130)):
            hypo=(lat,127.,depth)
            panel=[]
            for dt in offsets:
                data,sites,_,distances=align(obs,hypo,dt)
                panel.append(data)
                day=(obs['time'].timestamp+dt)/86400.
                clock=(24.*(day%1.)+127./15.)%24.
                source='previous_day' if shift else 'before' if dt<0 else 'after'
                groups.append((label.upper(),'early' if label.isnumeric() else 'late',lat,depth,
                               'day' if 6<=clock<18 else 'night',source))
                times.append([day,lat,127.,depth])
            blind_data,key=blind(np.stack(panel),distances,reference,rng)
            result=observed(blind_data,sites,networks)
            decisions.extend(result[key].reshape(len(offsets),len(LEVELS),len(networks)))
    delays=colocated_lag(m.com.catalog(),np.asarray(times))
    labels=[(*g[:-1],'day1' if lag<=1. else 'days2_7' if lag<=7. else 'later',g[-1])
            for g,lag in zip(groups,delays,strict=True)]
    return dict(seed=914117,block_seed=914119,scales_nm_s_at_1000_km=scales,
                median_nm_s=reference,levels_factor_magnitude=LEVELS,
                n_total=len(labels)*len(LEVELS),summary=summarize(decisions,labels,networks))
