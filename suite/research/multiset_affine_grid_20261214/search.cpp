// Frame search in the ambient function algebra, with no constraint input.
#include <algorithm>
#include <array>
#include <cassert>
#include <fstream>
#include <iostream>
#include <numeric>
#include <tuple>
#include <vector>
using namespace std;
constexpr int N = 455, L = 30, Q = 435, M = N * (N - 1) / 2;
using V = vector<int>;
using Mat = vector<V>;
int inv[13] = {0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12};
int wt(const V &v)
{
    return count_if(v.begin(), v.end(), [](int a) { return a != 0; });
}
Mat identity(int n)
{
    Mat a(n, V(n));
    for (int i = 0; i < n; i++) a[i][i] = 1;
    return a;
}
Mat inverse(Mat a)
{
    int n = a.size();
    Mat b = identity(n);
    for (int i = 0; i < n; i++) {
        int p = i;
        while (p < n && !a[p][i]) p++;
        assert(p < n);
        swap(a[i], a[p]);
        swap(b[i], b[p]);
        int d = inv[a[i][i]];
        for (int k = 0; k < n; k++) {
            a[i][k] = a[i][k] * d % 13;
            b[i][k] = b[i][k] * d % 13;
        }
        for (int j = 0; j < n; j++)
            if (j != i && a[j][i]) {
                int c = 13 - a[j][i];
                for (int k = 0; k < n; k++) {
                    a[j][k] = (a[j][k] + c * a[i][k]) % 13;
                    b[j][k] = (b[j][k] + c * b[i][k]) % 13;
                }
            }
    }
    return b;
}
Mat values(N, V(L + Q + 35)), linear(N, V(L));
V start(int run)
{
    V order(N);
    iota(order.begin(), order.end(), 0);
    if (run)
        stable_sort(order.begin(), order.end(),
                    [](int a, int b) { return wt(linear[a]) > wt(linear[b]); });
    Mat piv(L, V(L));
    V frame;
    for (int i : order) {
        V v = linear[i];
        for (int j = 0; j < L; j++)
            if (v[j]) {
                if (!piv[j][j]) {
                    int c = inv[v[j]];
                    for (int &x : v) x = x * c % 13;
                    piv[j] = v;
                    frame.push_back(i);
                    break;
                }
                int c = 13 - v[j];
                for (int k = j; k < L; k++) v[k] = (v[k] + c * piv[j][k]) % 13;
            }
        if (frame.size() == L) return frame;
    }
    abort();
}
struct Table {
    V f, off;
    Mat dir, tail;
    int cost = M + N - L;
    Table(V frame) : f(frame), dir(N, V(L)), tail(N, V(Q))
    {
        Mat a;
        for (int i : f) a.push_back(linear[i]);
        a = inverse(a);
        for (int j = 0; j < L; j++) dir[j] = a[j];
        for (int i = 0; i < N; i++)
            if (find(f.begin(), f.end(), i) == f.end()) {
                int r = L + off.size();
                off.push_back(i);
                cost += wt(linear[i]) - 1;
                for (int j = 0; j < L; j++)
                    for (int k = 0; k < L; k++) dir[r][j] += (13 - linear[i][k]) * a[k][j];
                for (int &x : dir[r]) x %= 13;
            }
        for (int j = 0; j < Q; j++) {
            V v = convert(L + j);
            cost += wt(v);
            for (int i = 0; i < N; i++) tail[i][j] = v[i];
        }
    }
    V convert(int col) const
    {
        V v(N);
        for (int i = 0; i < N; i++) {
            int y = i < L ? 0 : values[off[i - L]][col];
            for (int j = 0; j < L; j++) y += dir[i][j] * values[f[j]][col];
            v[i] = y % 13;
        }
        return v;
    }
    tuple<int, int, int, int> best() const
    {
        tuple<int, int, int> result = {0, -1, -1};
        int legal = 0;
        for (int p = L; p < N; p++) {
            // H[i][x] counts products with tail_i / tail_p = x.
            array<array<int, 13>, N> hist{};
            for (int i = 0; i < N; i++)
                if (i != p)
                    for (int j = 0; j < Q; j++)
                        if (tail[p][j]) hist[i][tail[i][j] * inv[tail[p][j]] % 13]++;
            int entering = off[p - L];
            for (int j = 0; j < L; j++)
                if (dir[p][j]) {
                    legal++;
                    int d = inv[dir[p][j]], delta = wt(linear[f[j]]) - wt(linear[entering]);
                    for (int i = 0; i < N; i++)
                        if (i != p) delta += hist[i][0] - hist[i][d * dir[i][j] % 13];
                    result = min(result, make_tuple(delta, j, entering));
                }
        }
        auto [delta, slot, site] = result;
        return {legal, delta, slot, site};
    }
};
void write(ostream &out, const V &v)
{
    for (int x : v) out.put(x);
}
int main(int argc, char **argv)
{
    assert(argc == 2);
    string d = argv[1];
    ifstream in(d + "/values.bin", ios::binary);
    for (int i = 0; i < N; i++) {
        for (int &x : values[i]) {
            x = in.get();
            assert(x >= 0 && x < 13);
        }
        copy_n(values[i].begin(), L, linear[i].begin());
    }
    assert(in.get() == EOF);
    ofstream trace(d + "/search.csv");
    trace << "run,step,cost,legal,delta,slot,site,frame\n";
    int score = 1000000;
    V winner;
    for (int run = 0; run < 2; run++) {
        V f = start(run);
        int expected = -1;
        for (int step = 0;; step++) {
            Table t(f);
            assert(expected < 0 || expected == t.cost);
            auto [legal, delta, j, i] = t.best();
            trace << run << "," << step << "," << t.cost << "," << legal << "," << delta << "," << j
                  << "," << i << ",";
            for (int k = 0; k < L; k++) trace << (k ? " " : "") << f[k];
            trace << "\n";
            cout << "frame " << run << " " << step << " " << t.cost << " " << legal << " " << delta
                 << endl;
            if (!delta) {
                if (t.cost < score) {
                    score = t.cost;
                    winner = f;
                }
                break;
            }
            expected = t.cost + delta;
            f[j] = i;
        }
    }
    Table t(winner);
    ofstream frame(d + "/frame.txt"), rules(d + "/rules.bin", ios::binary),
        map(d + "/map.bin", ios::binary);
    for (int i : winner) frame << i << " ";
    frame << "\n";
    for (int j = 0; j < Q; j++) write(rules, t.convert(L + j));
    for (int i : t.off)
        for (int j = 1; j < L; j++) rules.put(linear[i][j]);
    for (int j = 0; j < 35; j++) write(map, t.convert(L + Q + j));
    Mat b = values;
    for (auto &v : b) v.resize(N);
    auto dual = inverse(b);
    ofstream defs(d + "/definitions.bin", ios::binary);
    for (int i : t.off)
        for (int j = 0; j < N; j++) defs.put(dual[j][i]);
}
