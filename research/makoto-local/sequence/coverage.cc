// Independent all-cell activity census and exact top-area ranks.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <vector>
struct Cell { double m; int i; };
static bool higher(Cell a,Cell b) {
    return a.m==b.m ? a.i<b.i : a.m>b.m;
}
static constexpr int K=6520,N=130392;
extern "C" int check(int h, const double *mu, const int16_t *y, const double *fields,
                     const double *params,int n,const int32_t *cells,const double *mass,
                     const double *adj,double *out) {
    thread_local std::vector<Cell> fixed, work;
    fixed.clear();
    int row=0;
    double expected=0,gain=0;
    for(int i=0;i<N;i++) {
        const double *v=fields+8*i;
        double m;
        if(row<n && i==cells[row]) {
            m=mass[row++];
        } else {
            const double base=mu[i]*v[1];
            const double p=-std::expm1(h==30 ? -params[0]*base :
                        -std::log1p(params[2]*params[1]*base)/params[2]);
            const double old=p+p*(1-p)*(v[2]-1)+(base-p)*v[3];
            const int hot=mu[i]/(h*v[4])>3;
            m=old*std::pow(mu[i]*v[0]/old,.4)*v[5+hot];
            fixed.push_back({m,i});
        }
        expected+=m;
        if(y[i]) gain+=y[i]*std::log(m/mu[i]);
        gain+=mu[i]-m;
    }
    if(row!=n || int(fixed.size())<=K) return 1;
    out[0]=expected;
    out[1]=gain;
    std::nth_element(fixed.begin(),fixed.begin()+K,fixed.end(),higher);
    for(int k=0;k<4;k++) {
        work.assign(fixed.begin(),fixed.begin()+K);
        for(int j=0;j<n;j++) work.push_back({mass[j]*(k?adj[3*j+k-1]:1.),cells[j]});
        if(n>0) std::nth_element(work.begin(),work.begin()+K,work.end(),higher);
        for(int j=0;j<K;j++) {
            int count=y[work[j].i];
            out[2+2*k]+=count;
            out[3+2*k]+=count>0;
        }
    }
    return 0;
}
