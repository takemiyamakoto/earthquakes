// All input and output shapes are checked in replay.py. This translation unit
// contains no fitting, model selection, date slicing or file I/O.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <vector>
namespace {
constexpr int N=130392, K=11, HITS=6520, F=38;
constexpr double bins[]={1e-6,1e-5,1e-4,.001,.01,.05,.1,.25,.5};
struct Cell { double rate; int id; };
inline bool before(const Cell& a, const Cell& b) {
    return a.rate==b.rate ? a.id<b.id : a.rate>b.rate;
}
inline double hazard(double x,const double* pars) {
    return std::log1p(pars[0]*pars[1]*x)/pars[1];
}
}
extern "C" int evaluate(const double* soon, const std::int16_t* y, const double* prev,
   const double* ratios, const double* params, const std::int32_t* reg, const std::int32_t* sector,
   int groups,int horizon,double* raw, double* area,double* quadrant) {
    thread_local std::vector<double> candidate;
    thread_local std::vector<Cell> cells[K];
    candidate.assign(soon,soon+N);
    std::nth_element(candidate.begin(),candidate.begin()+HITS-1,candidate.end(),std::greater<double>());
    // All base ratios exceed 0.5, new multipliers exceed 0.62 and all
    // combined ratios are below 3.1. A discarded row cannot be in the top set.
    const double threshold=.09*candidate[HITS-1];
    for(auto& v:cells)v.clear();
    for(int i=0;i<N;i++) {
        if(reg[i]<0 || reg[i]>=groups || sector[i]<0 || sector[i]>3)return 1;
        const double mu=soon[i];
        const int n=y[i], z=n>0;
        if(!(mu>0) || n<0)return 2;
        double* g=area+reg[i]*(K+1);
        double* s=quadrant+sector[i]*(K+1);
        g[0]+=n;s[0]+=n;
        double rates[K],probs[K],logvoid[K];
        rates[0]=mu;
        for(int j=0;j<4;j++)rates[j+1]=prev[4*i+j]*mu;
        for(int j=0;j<=4;j++){
            const double h = j==0 || (j==4 && horizon==30) ? params[0]*rates[j] :
                hazard(rates[j],params+1+2*(j==4 ? 0 : j-1));
            logvoid[j]=-h;
            probs[j]=-std::expm1(-h);
        }
        const double p=probs[4], m=rates[4];
        if(!(m>=p && p>0))return 3;
        const double* r=ratios+9*i;
        for(int j=0;j<6;j++) {
            const double ratio=r[j<3 ? j : j+3];
            const double delta=ratio-1;
            const double adjusted=p+p*(1-p)*delta;
            const double value=j<3 ? adjusted+(m-p)*r[j+3] : m*ratio;
            rates[j+5]=value;
            probs[j+5]=std::min(value,adjusted);
            logvoid[j+5]=value<adjusted ? std::log1p(-value) : logvoid[4]+std::log1p(-p*delta);
        }
        for(int j=0;j<K;j++) {
            const double rate=rates[j], chance=probs[j];
            if(!(rate>.30*mu && rate<3.10*mu && chance>0 && chance<=1 && chance<=rate+1.e-12))return 4;
            if(mu>=threshold)cells[j].push_back({rate,i});
            const double shift=z ? std::log(rate/mu) : 0.;
            const double change=n*shift+(mu-rate);
            g[j+1]+=change;s[j+1]+=change;
            double* a=raw+j*F;
            a[0]+=rate;a[1]+=change;a[2]+=shift;a[3]+=(n-z)*shift;
            a[4]+=(chance-z)*(chance-z);a[5]+=z ? std::log(chance) : logvoid[j];
            int b=0;
            while (b<9 && chance>=bins[b])b++;
            a[8+3*b]+=1;a[9+3*b]+=chance;a[10+3*b]+=z;
        }
    }
    for(int j=0;j<K;j++){
        auto& v=cells[j];
        if(v.size()<=HITS)return 5;
        std::nth_element(v.begin(),v.begin()+HITS,v.end(),before);
        for(int k=0;k<HITS;k++){
            raw[j*F+6]+=y[v[k].id];raw[j*F+7]+=(y[v[k].id]>0);
        }
    }
    return 0;
}
