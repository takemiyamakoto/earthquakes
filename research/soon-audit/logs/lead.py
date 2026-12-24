exec(open('dups.py').read().split("print('big',len(big)")[0])
ids='usp000gryd usp000gxaj usp000j6wm usb000jx4c usp000eunq usp000eamj usp000ht8d usp000jy3r usp000fm3y usp000fg7m usp000gvtu usp000awtc'.split()
B={b[4]:b for b in big}
E=D.datetime(1970,1,1)
for i in ids:
    a=B[i]; T=a[0]//86400*86400
    k=[s for s in small+big if T-10*86400<=s[0]<T and dist(a,s)<150]; k.sort()
    print(i,(E+D.timedelta(seconds=a[0])).isoformat()[:19],'M%.1f'%a[3],'| known at the issue, 10 days, 150 km:',len(k),[('%.1f h'%((T-s[0])/3600),'M%.1f'%s[3],s[4]) for s in k[-3:]])
