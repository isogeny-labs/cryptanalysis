// See README.md for the fixture format and build instructions.
#ifndef NET131_HOST
#    include <cuda_runtime.h>
#endif
#include "normalize.cuh"
#include <cstdlib>
#include <iomanip>
#include <iostream>
#include <string>
#include <vector>

using net131::Element;
using net131::Sample;

static bool parse(const std::string &s, bool fp, Element &v)
{
    // Certicom also writes 131-bit elements as 17 padded bytes.
    if (s.empty() || s.size() > 34) return false;
    v = {};
    for (char c : s) {
        unsigned digit;
        if (c >= '0' && c <= '9')
            digit = c - '0';
        else if (c >= 'a' && c <= 'f')
            digit = c - 'a' + 10;
        else if (c >= 'A' && c <= 'F')
            digit = c - 'A' + 10;
        else
            return false;
        v.hi = (v.hi << 4) | (v.mid >> 60);
        v.mid = (v.mid << 4) | (v.lo >> 60);
        v.lo = (v.lo << 4) | digit;
    }
    return net131::canonical(v, fp);
}

static void print(Element v)
{
    if (net131::equal(v, net131::invalid()))
        std::cerr << "invalid";
    else
        std::cerr << std::hex << v.hi << std::setfill('0') << std::setw(16) << v.mid
                  << std::setw(16) << v.lo << std::dec;
}

#ifndef NET131_HOST
static void check(cudaError_t status)
{
    if (status != cudaSuccess) {
        std::cerr << cudaGetErrorString(status) << '\n';
        std::exit(1);
    }
}
#endif

template <bool FP>
static void evaluate(const std::vector<Sample> &samples, std::vector<Element> &actual)
{
    const unsigned count = static_cast<unsigned>(samples.size());
#ifdef NET131_HOST
    for (unsigned i = 0; i < count; ++i) actual[i] = net131::normalize<FP>(samples[i]);
#else
    Sample *input = nullptr;
    Element *output = nullptr;
    check(cudaMalloc(&input, count * sizeof(Sample)));
    check(cudaMalloc(&output, count * sizeof(Element)));
    check(cudaMemcpy(input, samples.data(), count * sizeof(Sample), cudaMemcpyHostToDevice));
    check(cudaMemset(output, 0xff, count * sizeof(Element)));
    net131::normalize_net<FP><<<(count + 127) / 128, 128>>>(input, output, count);
    check(cudaGetLastError());
    check(cudaMemcpy(actual.data(), output, count * sizeof(Element), cudaMemcpyDeviceToHost));
    check(cudaFree(output));
    check(cudaFree(input));
#endif
}

int main()
{
    std::string curve;
    long long length;
    if (!(std::cin >> curve >> length) || length <= 0 || length > (1 << 20)) {
        std::cerr << "Invalid header\n";
        return 2;
    }
    const bool fp = curve == "ECCp-131" || curve == "ECCp-130";
    if (!fp && curve != "ECC2K-130" && curve != "ECC2-131" && curve != "ECC2-130") {
        std::cerr << "Unknown curve\n";
        return 2;
    }
    const auto count = static_cast<unsigned>(length);
    std::vector<Sample> samples(count);
    std::vector<Element> expected(count), actual(count);
    for (unsigned i = 0; i < count; ++i) {
        std::string a, b, c, v, r;
        int m, n;
        Sample &s = samples[i];
        if (!(std::cin >> a >> b >> c >> m >> n >> v >> r) || m < -128 || m > 127 || n < -128 ||
            n > 127 || !parse(a, fp, s.a) || !parse(b, fp, s.b) || !parse(c, fp, s.c) ||
            !parse(v, fp, s.value) || (r != "invalid" && !parse(r, fp, expected[i]))) {
            std::cerr << "Invalid sample " << i << '\n';
            return 2;
        }
        s.m = static_cast<signed char>(m);
        s.n = static_cast<signed char>(n);
        if (r == "invalid") expected[i] = net131::invalid();
    }
    if (!(std::cin >> std::ws).eof()) {
        std::cerr << "Unexpected trailing data\n";
        return 2;
    }
#ifdef NET131_HOST
    const char *backend = "host";
#else
    const char *backend = "CUDA";
#endif
    if (fp)
        evaluate<true>(samples, actual);
    else
        evaluate<false>(samples, actual);
    for (unsigned i = 0; i < count; ++i) {
        if (!net131::equal(actual[i], expected[i])) {
            std::cerr << backend << ' ' << curve << " sample " << i << " expected ";
            print(expected[i]);
            std::cerr << " got ";
            print(actual[i]);
            std::cerr << '\n';
            return 1;
        }
    }
    std::cout << backend << ' ' << curve << " matched " << count << " Rust samples\n";
}
