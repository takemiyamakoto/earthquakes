// One exact pass over each count forecast. Summaries never fit the curve
// applied to their own block. Wrappers check shapes before entering C++.
#include <cmath>
#include <cstdint>

namespace {
constexpr double edge[9] = {1e-6, 1e-5, 1e-4, 1e-3, .01, .05, .1, .25, .5};
constexpr double knot[7] = {0., .001, .01, .05, .25, 1., 4.};
constexpr int fields = 36;

inline void add(double* r, double p, double hazard, bool y, bool high) {
    r[0] += (p - y) * (p - y);
    r[1] += y ? std::log(p) : -hazard;
    if (high) {
        ++r[2];
        r[3] += p;
        r[4] += y;
        r[5] += (p-y)*(p-y);
    }
    int j=0;
    while (j<9 && p>=edge[j]) ++j;
    r[6+j*3] += 1.;
    r[7+j*3] += p;
    r[8+j*3] += y;
}
}

extern "C" int evaluate(std::int64_t n, const double* counts, const std::uint16_t* labels,
                       double q, int methods, const double* slopes,
                       double* exposure, double* result) {
    if (methods<3 || methods>4) return 1;
    double prefix[2][7]{};
    for (int c=0; c<methods-2; ++c)
        for (int j=1; j<7; ++j)
            prefix[c][j]=prefix[c][j-1]+slopes[c*7+j-1]*(knot[j]-knot[j-1]);
    for (std::int64_t i=0; i<n; ++i) {
        const double x=counts[i];
        if (!(x>0. && std::isfinite(x))) return 2;
        const bool y=labels[i]>0;
        int j=0;
        while (j<6 && x>knot[j+1]) {
            exposure[j]+=knot[j+1]-knot[j];
            ++j;
        }
        const double last=x-knot[j];
        exposure[j]+=last;
        const double reference=-std::expm1(-q*x);
        const bool high=reference>=.5;
        add(result, reference, q*x, y, high);
        add(result+fields, x/(1.+x), std::log1p(x), y, high);
        for (int c=0; c<methods-2; ++c) {
            const double h=prefix[c][j]+slopes[c*7+j]*last;
            add(result+fields*(c+2), -std::expm1(-h), h, y, high);
        }
    }
    return 0;
}
