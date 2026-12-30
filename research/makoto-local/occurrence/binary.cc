// Binary occupancy, one complete issue. Python validates all buffer dimensions.
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <vector>

namespace {
constexpr int N=130392, K=7, KEEP=6520, F=45;
constexpr double edge[]={1e-6,1e-5,1e-4,.001,.01,.05,.1,.25,.5};
struct Cell { double p; int id; };
inline bool higher(const Cell &a, const Cell &b){
    return a.p==b.p ? a.id<b.id : a.p>b.p;
}
inline int bucket(double m, int k, int lo,int hi) {
    return std::clamp(int(std::floor(k*std::log2(m)+.5)),lo,hi)-lo;
}
}

extern "C" int issue(int h, const double *soon,const double *attenuated,
    const double *ratio, const double *anchor, const double *relative,
    const int32_t *report,const int32_t *profile,const int16_t *count,
    const double *param,const double *effects,const double *mark,
    const double *move,double *score,double *stats) {
    thread_local std::vector<std::array<double,K>> chances(N);
    thread_local std::vector<double> lower(N);
    thread_local std::vector<Cell> eligible;
    for (int i=0;i<N;i++){
        if (report[i]<0 || report[i]>=5 || profile[i]<0 || profile[i]>=9
            || !(relative[i]>0) || !(anchor[i]>0) || count[i]<0) return 1;
        const double mu=soon[i]*attenuated[i];
        const double hazard=h==30 ? param[0]*mu :
            std::log1p(param[1]*param[2]*mu)/param[2];
        const double p=-std::expm1(-hazard), d=ratio[9*i+2]-1;
        const double a=p+p*(1-p)*d;
        const double oldMean=a+(mu-p)*ratio[9*i+5];
        const double m=anchor[i]*std::exp(.5*effects[7*i+(relative[i]>3 ? 5:2)]);
        if (!(m>0 && a>0 && a<=1)) return 2;
        const int context=(bucket(relative[i],1,-3,8)*5+report[i])*9+profile[i];
        const double b=-std::expm1(-m)*mark[bucket(m,2,-36,12)*540+context];
        if (!(b>0 && b<1)) return 3;
        const int ct=(bucket(a,1,-23,0)*540+context)*3+(b*1.08<a ? 0 : (b>1.08*a ? 2 : 1));
        const double base=h==1 ? .35*a+.65*b : a;
        const int n=count[i], z=n>0;
        const double w=base*(1-base), emphasis=1+5*w;
        stats[2*ct]+=emphasis*(z-base);
        stats[2*ct+1]+=emphasis*w;
        auto &v=chances[i];
        v[0]=-std::expm1(-param[0]*soon[i]);
        v[1]=a; v[2]=b; v[3]=base;
        const double oldLog=-hazard+std::log1p(-p*d);
        const double origin=h==1 ? std::log1p(-base):oldLog;
        double none[K]={-param[0]*soon[i],oldLog,std::log1p(-b),origin};
        for (int k=0;k<3;k++){
            const double q=move[3*ct+k];
            v[4+k]=std::min(1.,base*(1+q)/(1+base*q));
            none[4+k]=origin-std::log1p(base*q);
        }
        lower[i]=1;
        for (int k=0;k<K;k++){
            const double r=v[k];
            if (!(r>0 && r<=1 && std::isfinite(none[k]))) return 4;
            lower[i]=std::min(lower[i],r);
            double *t=score+F*k;
            t[0]+=(r-z)*(r-z);
            t[1]+=z ? std::log(r) : none[k];
            t[2]+=r>oldMean;
            int j=0; while (j<9 && r>=edge[j]) ++j;
            t[5+3*j]+=1; t[6+3*j]+=r; t[7+3*j]+=z;
            for (int j=0;j<(r>=.8 ? 3 : r>=.5 ? 2 : r>=.1 ? 1 : 0);j++){
                t[35+3*j]+=1; t[36+3*j]+=r; t[37+3*j]+=z;
            }
            if(a>=.5)t[44]+=r;
        }
    }
    // At least KEEP cells reach this threshold for every forecast.
    std::nth_element(lower.begin(),lower.begin()+KEEP-1,lower.end(),std::greater<double>());
    double threshold=lower[KEEP-1];
    for(int k=0;k<K;k++){
        eligible.clear();
        for(int i=0;i<N;i++) if(chances[i][k]>=threshold)
            eligible.push_back({chances[i][k],i});
        if(eligible.size()<KEEP)return 5;
        std::nth_element(eligible.begin(),eligible.begin()+KEEP,eligible.end(),higher);
        for(int j=0;j<KEEP;j++) {
            int n=count[eligible[j].id];
            score[F*k+3]+=n>0;
            score[F*k+4]+=n;
        }
    }
    return 0;
}
