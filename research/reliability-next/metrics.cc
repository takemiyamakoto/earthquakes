// A caller supplies all 130392 labels and positive means for one issue.
// Every array is sized and type-checked at the Python boundary.
#include <algorithm>
#include <cmath>
#include <cstdint>

namespace {
constexpr int W=6; // new ridge, new CART, selected, prior ridge, prior CART, prior Deep
constexpr int F=36;
constexpr int K=4096;
constexpr int N=130392;
constexpr double bins[9]={1e-6,1e-5,1e-4,.001,.01,.05,.1,.25,.5};

inline void measure(double* result, double hazard, int y, bool high) {
    const double p=-std::expm1(-hazard);
    const double d=p-y;
    result[0]+=d*d;
    result[1]+=y?std::log(p):-hazard;
    if(high){
        result[2]+=1;
        result[3]+=p;
        result[4]+=y;
        result[5]+=d*d;
    }
    int b=0;
    while (b<9 && p>=bins[b])++b;
    result[6+3*b]+=1;
    result[7+3*b]+=p;
    result[8+3*b]+=y;
}
}
extern "C" int census(const double* mu, const std::int16_t* obs,
                      const double* factors,const std::int32_t* reg,int nreg,
                      const std::int32_t* sector,double q,const double* curves,
                      double* area,double* quadrants,double* prob,double* hist,
                      double* raw,double* day) {
    for(int i=0;i<N;++i){
        if(reg[i]<0 || reg[i]>=nreg || sector[i]<0 || sector[i]>=4 ||
           obs[i]<0 || !(mu[i]>0 && std::isfinite(mu[i])))return 1;
        const double m=mu[i];
        const int n=obs[i];
        const int z=n>0;
        double* a=area+(W+1)*reg[i];
        double* s=quadrants+(W+1)*sector[i];
        a[0]+=n;s[0]+=n;
        raw[0]+=n;
        raw[1]+=m;
        raw[2]+=z;
        if(n)raw[3]+=n*std::log(m);
        measure(prob,q*m,z,q*m>=std::log(2.));
        for (int k=0;k<W;++k){
            const double r=factors[i*W+k];
            if(!(r>.4 && r<2.3))return 2;
            const double rate=m*r;
            const double shift=n?std::log(r):0.;
            const double gain=n*shift+m*(1.-r);
            day[k]+=gain;
            a[k+1]+=gain;
            s[k+1]+=gain;
            raw[4+3*k]+=rate;
            raw[5+3*k]+=shift;
            raw[6+3*k]+=(n-z)*shift;
            if(k>=3)continue;
            int b=std::clamp(static_cast<int>((std::log(rate)+24.)*128.),0,K-1);
            double* bin=hist+(k*K+b)*3;
            bin[0]+=1.;
            bin[1]+=rate;
            bin[2]+=z;
            const bool high=q*rate>=std::log(2.);
            const double h=std::log1p(curves[2*k]*curves[2*k+1]*rate)/curves[2*k+1];
            measure(prob+(k+1)*F,h,z,high);
            if(k==2)measure(prob+4*F,q*rate,z,high);
        }
    }
    return 0;
}
