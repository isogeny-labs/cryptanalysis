// Independent checks by cofactors and by changing row coordinates.
#include <algorithm>
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
using Frame = array<int, 4>;
using Data = array<int, 10>;
int mod(int x) { return (x % 13 + 13) % 13; }
int weight[6][28561];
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
void check_frames(const vector<Data> &rows, int count, int best, const vector<Frame> &wins)
{
    int n = rows.size(), fixed = n * (n - 1) / 2 + n - 4;
    for (auto &r : rows)
        for (int j = 1; j < 4; j++) fixed += r[j] != 0;
    for (int code = 0; code < 28561; code++) {
        int w = 0;
        for (int j = 0; j < 4; j++) w += coeff(code, j) != 0;
        for (auto &tab : weight) tab[code] = w;
        for (auto &r : rows) {
            int y = 0;
            for (int j = 0; j < 4; j++) y += coeff(code, j) * r[j];
            for (int p = 0; p < 6; p++) weight[p][code] += y % 13 != r[p + 4];
        }
    }
    int seen = 0;
    for (int l = 3; l < n; l++)
        for (int k = 2; k < l; k++)
            for (int j = 1; j < k; j++)
                for (int i = 0; i < j; i++) {
                    const Data *a[] = {&rows[i], &rows[j], &rows[k], &rows[l]};
                    int co[4][4], det = 0;
                    for (int s = 0; s < 4; s++) {
                        for (int h = 0; h < 4; h++) co[s][h] = minor3(a, s, h);
                        det += co[s][0] * (*a[s])[0];
                    }
                    if (det % 13 == 0) continue;
                    count--;
                    int inv = 1;
                    while (inv * det % 13 != 1) inv++;
                    int cost = fixed;
                    for (auto r : a)
                        for (int h = 1; h < 4; h++) cost -= (*r)[h] != 0;
                    for (int p = 0; p < 6; p++) {
                        int code = 0;
                        for (int h = 3; h >= 0; h--) {
                            int v = 0;
                            for (int s = 0; s < 4; s++) v += co[s][h] * (*a[s])[4 + p];
                            code = 13 * code + inv * v % 13;
                        }
                        cost += weight[p][code];
                    }
                    assert(cost >= best);
                    if (cost == best) {
                        assert(find(wins.begin(), wins.end(), Frame{i, j, k, l}) != wins.end());
                        seen++;
                    }
                }
    assert(count == 0 && seen == (int)wins.size() && seen > 0);
}
// Enumerate in the proposed basis, normalized at the last active row.
void check_flag(int n)
{
    int size = 1;
    int w[6] = {};
    vector<vector<int>> b(6, vector<int>(n + 6));
    for (int k = 0; k < 6; k++) {
        cin >> w[k];
        for (int &x : b[k]) cin >> x;
        assert(k == 0 || w[k] >= w[k - 1]);
        for (int code = 0; code < size; code++) {
            auto row = b[k];
            for (int z = code, j = 0; z > 0; z /= 13, j++)
                for (int i = 0; i < n + 6; i++) row[i] += (z % 13) * b[j][i];
            int terms = 0;
            for (int x : row) terms += x % 13 != 0;
            assert(terms >= w[k] && (code != 0 || terms == w[k]));
        }
        size *= 13;
    }
}
int main()
{
    for (int t = 0; t < 13; t++) {
        int n, count, best, s;
        cin >> n >> count >> best >> s;
        vector<Data> rows(n);
        for (auto &r : rows)
            for (int &x : r) cin >> x;
        vector<Frame> wins(s);
        for (auto &f : wins) {
            for (int &x : f) cin >> x;
            check_flag(n);
        }
        assert(cin);
        check_frames(rows, count, best, wins);
    }
}
