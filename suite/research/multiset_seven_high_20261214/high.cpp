#include <sstream>
constexpr int D = 45;
#include "restricted.hpp"
using I = long long;
int used[N], base;
I cost[N], mem[8192][4];
Col c[13], v;
long long checked;
int hit[N], met[N];
int nextbit(int left)
{
    int a = left & ~588;
    if (!a) a = left & 12;
    return __builtin_ctz(a ? a : left);
}
// Minimum remaining charge on disjoint covers. Bit h records the two heavy obligations already met.
I best(int left, int h)
{
    if (!left) return h == 3 ? 0 : 10000000000000LL;
    I &r = mem[left][h];
    if (r != -1) return r;
    r = 10000000000000LL;
    for (int i : c[nextbit(left)])
        if (!(hit[i] & ~left)) r = min(r, cost[i] + best(left ^ hit[i], h | met[i]));
    return r;
}
// Once only small fibers remain, restrict to the prefix. A forced zero persists under extension.
void walk(int left, int h, I fee)
{
    if (fee + best(left, h) >= 0) return;
    if (!(left & ~588) && __builtin_popcount(left) <= 2) {
        Test &t = cache[base ^ left];
        if (t.d < 0) t.setup(base ^ left);
        ++checked;
        if (t.cost(v)) return;
        assert(left);
    }
    for (int i : c[nextbit(left)])
        if (!(hit[i] & ~left)) {
            v.push_back(i);
            walk(left ^ hit[i], h | met[i], fee + cost[i]);
            v.pop_back();
        }
}
int main(int argc, char **argv)
{
    assert(argc == 2);
    for (int i = 1; i < 13; i++)
        for (int j = 1; j < 13; j++)
            if (i * j % 13 == 1) inv[i] = j;
    ifstream f(argv[1]);
    for (int i = 0, t; i < N; i++) {
        f >> mask[i] >> t;
        for (int &a : z[i]) f >> a;
        assert(f);
    }
    int n, tables;
    cin >> n >> tables;
    assert(n == 11 && tables > 0);
    for (int j = 0; j < n; j++) {
        int i;
        cin >> i;
        assert(cin && i >= 0 && i < N && !used[i]);
        used[i] = 7475;
    }
    int negative = 0;
    for (int k = 0; k < tables; k++) {
        I fee, miss[13], price[N][13]{};
        cin >> fee;
        for (I &x : miss) cin >> x;
        for (int i = 0; i < N; i++)
            for (int j = 0; j < 13; j++)
                if (mask[i] >> j & 1) {
                    cin >> price[i][j];
                    assert(cin && price[i][j] >= 0 && price[i][j] <= 1000000000LL);
                }
        for (int b = 1; b < 8192; b *= 2)
            if (b & 7475)
                for (int e : {0, 4, 8, 64, 512}) {
                    base = 8191 ^ b ^ e;
                    for (auto &a : c) a.clear();
                    for (auto &x : mem)
                        for (auto &y : x) y = -1;
                    for (int i = 0; i < N; i++) {
                        hit[i] = mask[i] & base;
                        if (used[i] & hit[i]) continue;
                        met[i] =
                            ((hit[i] & 4130) && __builtin_popcount(mask[i] & 4130) >= 2 ? 1 : 0) |
                            ((hit[i] & 2320) && __builtin_popcount(mask[i] & 2320) >= 2 ? 2 : 0);
                        cost[i] = 0;
                        for (int j = 0; j < 13; j++)
                            if (hit[i] >> j & 1) {
                                c[j].push_back(i);
                                cost[i] += price[i][j];
                            }
                    }
                    I start = fee + miss[__builtin_ctz(b)] + (e ? miss[__builtin_ctz(e)] : 0);
                    if (start + best(base, 0) < 0) {
                        negative++;
                        walk(base, 0, start);
                    }
                }
    }
    string extra;
    assert(!(cin >> extra));
    cout << negative << " negative minima, " << checked << " restricted checks" << endl;
}
