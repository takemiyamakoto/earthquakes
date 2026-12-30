// Single issue. Arrays are validated by the caller. No fitting or I/O here.
#include <algorithm>
#include <cmath>
#include <cstdint>

namespace {
constexpr int M = 11, B = 13, F = 8 + 10 * B;
constexpr double x[M] = {-20,-16,-12,-9,-6,-4,-2,0,2,4,6};
constexpr double edges[] = {1e-6,1e-5,1e-4,.001,.01,.05,.1,.25,.5};
inline int bin(double p) {
    int j = 0;
    while (j < 9 && p >= edges[j]) ++j;
    return j;
}
inline double square(double a) { return a * a; }

// Adjacent entries suffice for both interpolation and X'WX.
inline double adjustment(double h, double b, int z, const double *coef, double *mom) {
    double logh = std::log2(h);
    int j = 0;
    while (j < M-2 && logh >= x[j+1]) ++j;
    double v = std::clamp((logh - x[j]) / (x[j+1] - x[j]), 0., 1.);
    double u = 1. - v, w = b * (1. - b);
    double *g = mom + 3*j;
    g[0] += (z-b)*u; g[3] += (z-b)*v;
    g[1] += w*u*u; g[4] += w*v*v; g[2] += w*u*v;
    return b + w * (u*coef[j] + v*coef[j+1]);
}
}

extern "C" int grade(int n, int horizon, const double *soon,
    const std::int16_t *counts, const double *factor, const double *ratios,
    const double *pars, const double *coefficients, double *out, double *moments) {
    for (int i=0; i<n; ++i) {
        const double m = soon[i] * factor[i];
        const double hazard = horizon == 30 ? pars[0]*m :
            std::log1p(pars[1]*pars[2]*m)/pars[2];
        const double p = -std::expm1(-hazard);
        if (!(m >= p && p > 0) || counts[i] < 0) return 1;
        const int z = counts[i] > 0;
        const double *r = ratios + 9*i;
        for (int j = 0; j < 4; ++j) {
            double mean = soon[i], h = pars[0]*mean, a;
            if (j == 0) {
                a = -std::expm1(-h);
            } else {
                const double delta = r[j-1]-1;
                a = p + p*(1-p)*delta;
                h = hazard - std::log1p(-p*delta);
                mean = a + (m-p)*r[j+2];
            }
            const double b = h/(1.+h);
            const double updated = adjustment(h,b,z,coefficients+M*j,moments+3*M*j);
            const double c = std::min(mean, updated);
            if (!(a>0 && a<=1 && b>0 && b<1 && b<=mean && c>0 && c<1)) return 2;
            const double loss = square(a-z), after = square(c-z);
            const double ll = z ? std::log(a) : -h;
            const double newll = z ? std::log(c) : std::log1p(-c);
            double *u = out + F*j;
            u[0] += mean;
            u[1] += loss; u[2] += ll;
            u[3] += after; u[4] += newll;
            u[5] += square(b-z); u[6] += z ? std::log(b) : -std::log1p(h);
            u[7] += updated > mean;
            // First seven entries hold a fixed original band.
            double *row = u + 8 + B * bin(a);
            row[0] += 1; row[1] += a; row[2] += z;
            row[3] += c; row[4] += b;
            row[5] += loss-after; row[6] += newll-ll;
            // Reassign bands separately under each conversion.
            row = u + 8 + B * bin(c);
            row[7] += 1; row[8] += c; row[9] += z;
            row = u + 8 + B * bin(b);
            row[10] += 1; row[11] += b; row[12] += z;
        }
    }
    return 0;
}
