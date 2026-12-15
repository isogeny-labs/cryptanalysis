// Reconstruct the witnesses from exponent triples and audit ranks with
// forward site pivots. The constructor uses packed bytes and reverse pivots.
#include <algorithm>
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
constexpr int n = 455;
using Row = array<int, n>;

using Word = vector<int>;
int mod(int x) { return (x % 13 + 13) % 13; }
int read_value()
{
    int x = cin.get();
    assert(x >= 0 && x < 13);
    return x;
}
vector<Word> words(int width, int degree, int first = 0)
{
    if (degree == 0) return {Word{}};
    vector<Word> out;
    for (int i = first; i < width; i++) {
        for (auto w : words(width, degree - 1, i)) {
            w.insert(w.begin(), i);
            out.push_back(w);
        }
    }
    return out;
}
// Incremental column ranks in evaluation coordinates, left-to-right.
struct Span {
    vector<Row> piv = vector<Row>(n);
    int rank = 0;
    void insert(Row a)
    {
        for (int i = 0; i < n; i++) {
            if (!a[i]) continue;
            auto &p = piv[i];
            if (!p[i]) {
                int inv = 1;
                while (inv * a[i] % 13 != 1) inv++;
                for (int j = i; j < n; j++) p[j] = a[j] * inv % 13;
                rank++;
                return;
            }
            int c = 13 - a[i];
            for (int j = i; j < n; j++) a[j] = (a[j] + c * p[j]) % 13;
        }
    }
};
Row times(const Row &a, const Row &b)
{
    Row v;
    for (int i = 0; i < n; i++) v[i] = a[i] * b[i] % 13;
    return v;
}

int main()
{
    vector<Row> base(3), pool;
    int site = 0;
    for (int z = 0; z < 13; z++)
        for (int y = 0; y <= z; y++)
            for (int x = 0; x <= y; x++) {
                base[0][site] = mod(x + y + z);
                base[1][site] = mod(x * y + (x + y) * z);
                base[2][site++] = mod(x * y * z);
            }
    Row one;
    one.fill(1);
    for (int d = 2; d <= 12; d++)
        for (int i = d; i >= 0; i--)
            for (int j = d - i; j >= 0; j--) {
                Row m = one;
                for (int k = 0; k < d; k++) m = times(m, base[k < i ? 0 : k < i + j ? 1 : 2]);
                pool.push_back(m);
            }
    assert(pool.size() == 451);
    for (int run = 0; run < 13; run++) {
        int width = cin.get(), cap = cin.get();
        assert(width >= 3 && width <= 29 && cap >= 2 && cap <= 12);
        auto vars = base;
        while ((int)vars.size() < width) {
            int count = cin.get();
            assert(count >= 16 && count <= 80);
            Row v{};
            for (int k = 0; k < count; k++) {
                int c = read_value();
                for (int p = 0; p < n; p++) v[p] = (v[p] + pool[k][p] * c) % 13;
            }
            vars.push_back(v);
        }
        Span s;
        for (int d = 0; d <= cap; d++) {
            for (auto w : words(width, d)) {
                Row m = one;
                for (int i : w) m = times(m, vars[i]);
                s.insert(m);
            }
            cout << s.rank << " ";
            if (d == 1) assert(s.rank == width + 1);
        }
        assert(s.rank == n);
        Span affine;
        affine.insert(one);
        for (auto v : vars) affine.insert(v);
        for (int k = 0; k < (int)pool.size(); k++) {
            int r = affine.rank;
            affine.insert(pool[k]);
            if (affine.rank != r) cout << k << " ";
        }
        assert(affine.rank == n);
        cout << endl;
    }
    assert(cin.get() == EOF);
}
