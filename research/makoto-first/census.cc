// Evaluate the state table and conditional mark conversion on every cell.
// Python validates shapes, consumes the old forecasts and checks totals.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <functional>
#include <vector>

namespace {
constexpr int N = 130392, KEEP = 6520, K = 9, F = 38;
constexpr double edges[] = {1e-6, 1e-5, 1e-4, .001, .01, .05, .1, .25, .5};
struct Cell { double m; int i; };
bool before(const Cell &a, const Cell &b) {
    return a.m == b.m ? a.i < b.i : a.m > b.m;
}
int bucket(double x, double scale, int low, int high) {
    return std::clamp(int(std::floor(std::log2(x)*scale+.5)), low, high)-low;
}
void probability(double p, double survival, int z, double *out) {
    out[4] += (p-z)*(p-z);
    out[5] += z ? std::log(p) : survival;
    int b=0;
    while (b<9 && p>=edges[b]) ++b;
    out[8+3*b] += 1;
    out[9+3*b] += p;
    out[10+3*b] += z;
}
}
extern "C" int score(const double *soon, const double *anchor,
    const double *rel, const int32_t *report, const int32_t *profile,
    const int16_t *y, const double *effects, const double *q,
    const int32_t *reg, const int32_t *sector, const double *oldp, double scale,
    int groups, double *out, double *areas, double *quadrants) {
    thread_local std::vector<double> cut;
    thread_local std::vector<Cell> cells[K];
    cut.assign(soon,soon+N);
    std::nth_element(cut.begin(),cut.begin()+KEEP-1,cut.end(),std::greater<double>());
    // The ratio bounds are checked for every method before discarding a row.
    const double floor=.04*cut[KEEP-1];
    for (auto &v:cells) v.clear();
    for (int i=0;i<N;i++) {
        const double mu=soon[i], base=anchor[i];
        const int n=y[i], z=n>0;
        if (!(mu>0 && base>0 && rel[i]>0) || n<0 || report[i]<0 || report[i]>4 ||
            profile[i]<0 || profile[i]>8 || reg[i]<0 || reg[i]>=groups || sector[i]<0 ||
            sector[i]>3 || !(oldp[i]>0 && oldp[i]<=1)) return 1;
        const int key=(bucket(rel[i],1,-3,8)*5+report[i])*9+profile[i];
        const double *v = effects+7*i;
        const int hot = rel[i]>3 ? 3 : 0;
        double rates[K]={base};
        for (int j=0;j<4;j++) {
            const double e=std::exp((j==3 ? v[6] : v[hot+j])*.5);
            rates[j==3 ? 7 : j+1]=base*e;
            rates[j==3 ? 8 : j+4]=base*e*e;
        }
        double *a=areas+K*reg[i], *s=quadrants+K*sector[i];
        for (int j=0;j<K;j++) {
            const double m=rates[j];
            if (!(m>.20*mu && m<4.95*mu)) return 2;
            if (mu>=floor) cells[j].push_back({m,i});
            double *r=out+F*j;
            const double d=z ? std::log(m/mu) : 0.;
            const double change=n*d+(mu-m);
            r[0]+=m; r[1]+=change; r[2]+=d; r[3]+=(n-z)*d;
            a[j]+=change; s[j]+=change;
            if (j==0) {
                probability(-std::expm1(-scale*m),-scale*m,z,r);
                continue;
            }
            const int slot=bucket(m,2,-36,12)*540+key;
            const double *mark=q+slot*3;
            const double upper=-std::expm1(-m);
            const double p=upper*mark[j>=7 ? 2 : (j-1)%3];
            if (!(p>0 && p<=m && p<1)) return 3;
            probability(p,std::log1p(-p),z,r);
            if (j==3 || j==6) {
                double *control=out+F*(j==3 ? K : K+4);
                for (int k=0;k<2;k++) {
                    const double other=upper*mark[k];
                    probability(other,std::log1p(-other),z,control+F*k);
                }
                const double earlier=std::min(m,oldp[i]);
                probability(earlier,std::log1p(-earlier),z,control+2*F);
                probability(upper,-m,z,control+3*F);
            }
        }
    }
    for (int j=0;j<K;j++) {
        auto &v=cells[j];
        if (v.size()<=KEEP) return 4;
        std::nth_element(v.begin(),v.begin()+KEEP,v.end(),before);
        for(int k=0;k<KEEP;k++) {
            out[F*j+6]+=y[v[k].i];
            out[F*j+7]+=y[v[k].i]>0;
        }
    }
    return 0;
}
