// Local and global allocation on one grid, plus moments for future training only.
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <vector>
namespace {
constexpr int D=10, P=5, K=129*129, D2=12;
using Numbers=std::array<double,4>;
struct Cell {
    std::array<int,P> k;
    explicit Cell(const int16_t* z) {
        for(int p=0;p<P;++p) k[p]=(64+z[2*p])*129+64+z[2*p+1];
    }
};
void add(const int16_t* z,Cell key,double exposure,double y,double* hist) {
    for(int p=0;p<P;++p) {
        auto bin=hist+(p*K+key.k[p])*D2;
        bin[0]+=exposure; bin[1]+=y;
        for(int j=0;j<D;++j)bin[2+j]+=z[j]*(exposure/16.);
    }
}
Numbers rates(const int16_t* z,Cell key,const double* beta,const double* grid) {
    double a=0.,b=0.,blend=0.,cart=0.,ablate=0.;
    for(int j=0;j<D;++j){
        a+=(beta[j+1]/16.)*z[j];
        b+=(beta[D+2+j]/16.)*z[j];
    }
    for(int p=0;p<P;++p){
        int i=(p*K+key.k[p])*2;
        blend+=grid[i];
        cart+=grid[i+1];
        ablate+=grid[i+2*P*K];
    }
    Numbers out={.8*a+.4*blend,.8*a,.8*a+.4*cart,.8*b+.4*ablate};
    for(double& x:out)x=std::exp(std::clamp(x,-.5,.5));
    return out;
}
}
extern "C" int evaluate(int n,int nr,const int64_t* region,const int16_t* z,
    const double* m,const int16_t* actual,const double* beta,const double* grid,
    const int32_t* changed,const int16_t* alt,double* hist,
    double* areas,double* gains,double* drift){
    std::vector<double> first(P*K*D2),second(P*K*D2),sums(nr+1);
    std::vector<Numbers> values(n*2),mass((nr+1)*2);
    for(int i=0;i<n;++i) {
        int r=region[i],other=changed[i];
        if(r<0||r>=nr||!(m[i]>0)||actual[i]<0)return 1;
        sums[r]+=m[i];sums[nr]+=m[i];
        auto x=z+i*D;
        Cell key(x);
        double f=(other<0?.5:.25);
        add(x,key,m[i]*f,actual[i]*f,first.data());
        values[2*i]=rates(x,key,beta,grid);
        if(other<0){
            values[2*i+1]=values[2*i];
        }else{
            auto x1=alt+other*D;
            Cell key1(x1);
            add(x1,key1,m[i]*.25,actual[i]*.25,second.data());
            values[2*i+1]=rates(x1,key1,beta,grid);
        }
        for(int s=0;s<2;++s)for(int j=0;j<4;++j) {
            double w=m[i]*values[2*i+s][j];
            mass[2*r+s][j]+=w;
            mass[2*nr+s][j]+=w;
        }
    }
    for(int i=0;i<P*K*D2;++i){
        hist[i]+=first[i];
        hist[i]+=second[i];
    }
    for(int r=0;r<=nr;++r)for(int s=0;s<2;++s)for(double& w:mass[2*r+s])w=w>0?sums[r]/w:1.;
    std::vector<Numbers> check((nr+1)*2);
    for(int i=0;i<n;++i) {
        int r=region[i];
        for(int s=0;s<2;++s)for(int h=0;h<2;++h)for(int j=0;j<4;++j){
            int p=(h==0?r:nr)*2+s;
            double ratio=values[2*i+s][j]*mass[p][j];
            if(!(ratio>0.36&&ratio<2.73))return 2;
            check[p][j]+=m[i]*ratio;
            double v=m[i]*(1.-ratio);
            if(actual[i])v+=actual[i]*std::log(ratio);
            areas[(s*nr+r)*8+h*4+j]+=v;
            gains[s*8+h*4+j]+=v;
        }
    }
    for(int r=0;r<=nr;++r)for(int s=0;s<2;++s)for(double w:check[2*r+s]){
        int h=r==nr;
        drift[h]=std::max(drift[h],std::abs(w-sums[r]));
    }
    return 0;
}
