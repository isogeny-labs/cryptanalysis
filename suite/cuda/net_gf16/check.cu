// Compare Rust's synthetic samples with the shared arithmetic or a CUDA launch.
// From suite/:
//   cargo run --release --example net_gf16 > /tmp/net16.txt
//   nvcc -std=c++17 cuda/net_gf16/check.cu -o /tmp/net16-device
//   /tmp/net16-device < /tmp/net16.txt
// CPU-only replay:
//   c++ -std=c++17 -DNET16_HOST -x c++ cuda/net_gf16/check.cu -o /tmp/net16-host
//   /tmp/net16-host < /tmp/net16.txt
#ifndef NET16_HOST
#    include <cuda_runtime.h>
#endif
#include "normalize.cuh"
#include <cstdlib>
#include <iostream>
#include <vector>

#ifndef NET16_HOST
static void check(cudaError_t status)
{
    if (status != cudaSuccess) {
        std::cerr << cudaGetErrorString(status) << '\n';
        std::exit(1);
    }
}
#endif

int main()
{
    unsigned count;
    if (!(std::cin >> count) || !count || count > (1u << 20)) {
        std::cerr << "Missing or invalid sample count\n";
        return 2;
    }
    std::vector<net16::Sample> samples(count);
    std::vector<unsigned char> expected(count), actual(count);
    for (unsigned i = 0; i < count; ++i) {
        unsigned a, b, c, value, result;
        int m, n;
        if (!(std::cin >> a >> b >> c >> m >> n >> value >> result) || (a | b | c | value) > 15 ||
            m < -128 || m > 127 || n < -128 || n > 127 || result > 16) {
            std::cerr << "Invalid sample " << i << '\n';
            return 2;
        }
        samples[i] = {static_cast<unsigned char>(a), static_cast<unsigned char>(b),
                      static_cast<unsigned char>(c), static_cast<signed char>(m),
                      static_cast<signed char>(n),   static_cast<unsigned char>(value)};
        expected[i] = static_cast<unsigned char>(result);
    }
    if (!(std::cin >> std::ws).eof()) {
        std::cerr << "Unexpected data after last sample\n";
        return 2;
    }
#ifdef NET16_HOST
    const char *backend = "host";
    for (unsigned i = 0; i < count; ++i) actual[i] = net16::normalize(samples[i]);
#else
    const char *backend = "CUDA";
    net16::Sample *input = nullptr;
    unsigned char *output = nullptr;
    const auto bytes = count * sizeof(net16::Sample);
    check(cudaMalloc(&input, bytes));
    check(cudaMalloc(&output, count));
    check(cudaMemcpy(input, samples.data(), bytes, cudaMemcpyHostToDevice));
    check(cudaMemset(output, 0xff, count));
    net16::normalize_gf16<<<(count + 127) / 128, 128>>>(input, output, count);
    check(cudaGetLastError());
    check(cudaMemcpy(actual.data(), output, count, cudaMemcpyDeviceToHost));
    check(cudaFree(output));
    check(cudaFree(input));
#endif
    for (unsigned i = 0; i < count; ++i) {
        if (actual[i] != expected[i]) {
            std::cerr << backend << " sample " << i << " expected " << unsigned(expected[i])
                      << " got " << unsigned(actual[i]) << '\n';
            return 1;
        }
    }
    std::cout << backend << " matched " << count << " Rust samples\n";
}
