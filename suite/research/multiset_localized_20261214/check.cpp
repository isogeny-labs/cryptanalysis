// Independent checks by cofactors and tabulated affine corrections.
#include <algorithm>
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
using Frame = array<int, 4>;
using Data = array<int, 4>;
int mod(int x) { return (x % 13 + 13) % 13; }

int coeff(int code, int i)
{
    constexpr int power[] = {1, 13, 169, 2197};
    return code / power[i] % 13;
}
int minor3(const Data *a[4], int i, int j)
{
    int x = (j + 1) % 4, y = (j + 2) % 4, z = (j + 3) % 4;
    auto &b = *a[(i + 1) % 4], &c = *a[(i + 2) % 4], &d = *a[(i + 3) % 4];
    // Cyclic shifts of three remaining rows/columns are even.
    int v = b[x] * (c[y] * d[z] - c[z] * d[y]) + b[y] * (c[z] * d[x] - c[x] * d[z]) +
            b[z] * (c[x] * d[y] - c[y] * d[x]);
    return mod((i + j) % 2 ? -v : v);
}

struct Product {
    int i, j;
    array<int, 64> y{};
    vector<unsigned char> price;
};
void verify()
{
    int n, count, best, s, num;
    cin >> n >> count >> best >> s >> num;
    assert(n >= 4 && n <= 64);
    vector<Frame> wins(s);
    for (auto &f : wins)
        for (int &x : f) cin >> x;
    vector<Data> rows(n);
    for (auto &r : rows)
        for (int &x : r) cin >> x;
    vector<Product> products(num);
    for (auto &p : products) {
        cin >> p.i >> p.j;
        for (int i = 0; i < n; i++) cin >> p.y[i];
        p.price.resize(28561);
    }
    assert(cin);
    // Price every possible four-term correction before visiting any frame.
    for (int code = 0; code < 28561; code++) {
        int w = 0;
        for (int j = 0; j < 4; j++) w += coeff(code, j) != 0;
        int predicted[64];
        for (int i = 0; i < n; i++) {
            int y = 0;
            for (int j = 0; j < 4; j++) y += coeff(code, j) * rows[i][j];
            predicted[i] = y % 13;
        }
        for (auto &p : products) {
            int cost = w;
            for (int i = 0; i < n; i++) cost += p.y[i] != predicted[i];
            p.price[code] = cost;
        }
    }
    int seen = 0;
    for (int l = 3; l < n; l++)
        for (int k = 2; k < l; k++)
            for (int j = 1; j < k; j++)
                for (int i = 0; i < j; i++) {
                    const Data *a[] = {&rows[i], &rows[j], &rows[k], &rows[l]};
                    int co[4][4], det = 0;
                    for (int u = 0; u < 4; u++) {
                        for (int h = 0; h < 4; h++) co[u][h] = minor3(a, u, h);
                        det += co[u][0] * (*a[u])[0];
                    }
                    if (det % 13 == 0) continue;
                    count--;
                    int inv = 1;
                    while (inv * det % 13 != 1) inv++;
                    int cost = n * (n - 1) / 2;
                    bool skip[67] = {};
                    for (int v : {i, j, k, l}) skip[v + 3] = true;
                    for (auto &p : products) {
                        if (skip[p.i] || skip[p.j]) continue;
                        auto &y = p.y;
                        int code = 0;
                        if (y[i] | y[j] | y[k] | y[l]) {
                            for (int h = 3; h >= 0; h--) {
                                int v = co[0][h] * y[i] + co[1][h] * y[j] + co[2][h] * y[k] +
                                        co[3][h] * y[l];
                                code = 13 * code + inv * v % 13;
                            }
                        }
                        cost += p.price[code];
                    }
                    assert(cost >= best);
                    if (cost == best) {
                        assert(find(wins.begin(), wins.end(), Frame{i, j, k, l}) != wins.end());
                        seen++;
                    }
                }
    assert(count == 0 && seen == (int)wins.size() && seen > 0);
}
int main()
{
    for (int t = 0; t < 13; t++) verify();
}
