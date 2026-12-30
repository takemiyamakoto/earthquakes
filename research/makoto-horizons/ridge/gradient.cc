// Gradient and objective for a clipped Poisson offset. Matrices are signed
// integer multiples of 1/32, tiled by columns so that each sweep is contiguous.
#include <algorithm>
#include <cmath>
#include <cstdint>

extern "C" double sweep(const int16_t* z, int p, int n, const double* mu,
                        const double* labels, const double* beta, const int32_t* active, double* gradient) {
    constexpr int tile = 512;
    constexpr int maxp = 29;
    alignas(64) double partial[maxp][tile] = {};
    alignas(64) double x[tile], residual[tile];
    double objective = 0.0;
    if (n < 1 || p < 1 || p > maxp) return NAN;
    for (int k = 0; k < n; k += tile, z += p*tile) {
        const int rows = std::min(tile, n-k);
        std::fill_n(x, tile, beta[0]);
        for (int j = 1; j < p; ++j) {
            if (beta[j] == 0) continue;
            const double slope = beta[j] / 32.;
            for (int i = 0; i < rows; i++) {
                x[i] += slope * z[j*tile+i];
            }
        }
        for (int i = 0; i < rows; i++) {
            const double eta = std::clamp(x[i], -.8, .8);
            const double expected = mu[k+i] * std::exp(eta);
            objective += labels[k+i]*eta + (mu[k+i]-expected);
            residual[i] = std::abs(x[i]) <= .8 ? labels[k+i]-expected : 0.;
        }
        for (int j = 0; j < p; ++j) {
            if (!active[j]) continue;
            for (int i = 0; i < rows; ++i) {
                partial[j][i] += residual[i] * z[j*tile+i];
            }
        }
    }
    for (int j = 0; j < p; ++j) {
        gradient[j] = 0;
        for (double v : partial[j]) gradient[j] += v / 32.;
    }
    return objective;
}
