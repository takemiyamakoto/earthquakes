// Complete-grid weekly probability metrics.
#include <algorithm>
#include <array>
#include <cmath>
#include <functional>
#include <vector>

namespace {
constexpr int N = 130392, K = 10, F = 48;
constexpr int CUTS[] = {6520, 652, 65};
constexpr double EDGE[] = {1e-6,1e-5,.0001,.001,.01,.05,.1,.25,.5};
struct Cell {double p; int id;};
bool higher(const Cell& a,const Cell& b) {
    return a.p == b.p ? a.id < b.id : a.p > b.p;
}
}
extern "C" int scores(const double *p,const double *n,const double *scaled,
                      const double *seq,double *out) {
    thread_local std::vector<double> lower(N);
    thread_local std::vector<Cell> pool;
    std::fill(lower.begin(),lower.end(),1.);
    for(int k=0;k<K;++k) {
        auto z=out+F*k;
        auto v=p+N*k;
        for (int i=0;i<N;++i) {
            const double x=v[i];
            const int occupied=n[i]>0;
            if (!(x>0 && x<=1 && n[i]>=0)) return 1;
            lower[i]=std::min(lower[i],x);
            const double logprob=occupied ? std::log(x) :
                (k==0 ? -scaled[i] : (k==4 ? -seq[i] : std::log1p(-x)));
            if(!std::isfinite(logprob)) return 2;
            z[0]+=(x-occupied)*(x-occupied);
            z[1]+=logprob;
            z[2]+=x>seq[i];
            int b=0;
            while(b<9 && x>=EDGE[b]) ++b;
            z[3+3*b]+=1; z[4+3*b]+=x; z[5+3*b]+=occupied;
            for(int j=0;j<(x>=.8 ? 3 : x>=.5 ? 2 : x>=.1 ? 1 : 0);++j) {
                z[33+3*j]+=1; z[34+3*j]+=x; z[35+3*j]+=occupied;
            }
        }
    }
    std::nth_element(lower.begin(),lower.begin()+6519,lower.end(),std::greater<double>());
    const double threshold=lower[6519];
    for(int k=0;k<K;++k) {
        pool.clear();
        for(int i=0;i<N;++i)if(p[k*N+i]>=threshold) pool.push_back({p[k*N+i],i});
        int j=0;
        for(int cut:CUTS) {
            if(int(pool.size())<cut)return 3;
            if(int(pool.size())>cut)std::nth_element(pool.begin(),pool.begin()+cut,pool.end(),higher);
            pool.resize(cut);
            for(auto a:pool){
                out[k*F+42+2*j]+=n[a.id]>0;
                out[k*F+43+2*j]+=n[a.id];
            }
            ++j;
        }
    }
    return 0;
}
