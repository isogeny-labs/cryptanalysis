// Joint C,D extensions of large projections. Adapted from #2881 cross.cpp.
#include <sstream>
#ifdef SIX
constexpr int D = 100;
#else
constexpr int D = 45;
#endif
#include "restricted.hpp"
int L = 7475;
int base, extra;
Col cand[13], support;

void visit(int s, int next)
{
    Test &t = cache[s];
    if (t.d < 0) t.setup(s);
    if (t.cost(support)) return;

    {
        cout << s;
        for (int p : support) cout << ' ' << p;
        cout << '\n';
    }
    for (int i = next; i < 13; i++)
        if (!(s >> i & 1) && ((588 >> i) & 1)) {
            int k = 0;
            for (int p : support) k += mask[p] >> i & 1;
            if (k == 1) visit(s | (1 << i), i + 1);
            if (!k)
                for (int p : cand[i])
                    if (!(mask[p] & s)) {
                        support.push_back(p);
                        visit(s | (1 << i), i + 1);
                        support.pop_back();
                    }
        }
}

// Quotient by the selected large columns. On any four residual rows,
// two further columns with nonzero heights must be proportional, or both zero.
using Block = array<unsigned short, 64>;
Block tail[D];
int lefts[32], rights[32], nl, nr, keys[65536];
int classes[28561];
bool zero[N];
void finish()
{
    const Test &t = cache[base];
    int m = support.size(), h = 0;
    int pivot[10], reduced[D][10]{};
    int sig[64]{}, count = 0;
    for (int i = 0; i < t.d && count < 4; i++) {
        int row[10]{};
        for (int j = 0; j < m; j++) row[j] = t.weights[support[j]][i];
        int factors[10]{};
        for (int l = 0; l < h; l++) {
            int f = (13 - row[pivot[l]] % 13) % 13;
            factors[l] = f;
            for (int j = 0; j < m; j++) row[j] += f * reduced[l][j];
        }
        int j = 0;
        while (j < m && row[j] % 13 == 0) j++;
        if (j < m) {
            pivot[h] = j;
            int f = inv[row[j] % 13];
            for (int u = 0; u < m; u++) reduced[h][u] = row[u] * f % 13;
            // Materialize tail for pivot only if later residuals need it.
            Block temp = tail[i];
            for (int l = 0; l < h; l++)
                for (int u = 0; u < 64; u++) temp[u] += factors[l] * tail[D - 1 - l][u];
            for (int u = 0; u < 64; u++) tail[D - 1 - h][u] = temp[u] * f % 13;
            h++;
        } else {
            Block temp = tail[i];
            for (int l = 0; l < h; l++)
                for (int u = 0; u < 64; u++) temp[u] += factors[l] * tail[D - 1 - l][u];
            for (int u = 0; u < 64; u++) sig[u] = 13 * sig[u] + temp[u] % 13;
            count++;
        }
    }
    for (int j = 0; j < nl; j++) keys[classes[sig[j]]] |= 1 << j;
    // Zero columns allow any height. Cache failures after dropping
    // such columns, then extend every successful choice separately.
    int left_bad[32]{}, right_bad[32]{}, both_bad = 0;
    for (int j = 0; j < nr; j++) {
        int bits = keys[classes[sig[j + 32]]];
        if (!bits) continue;
        support.push_back(rights[j]);
        for (; bits; bits &= bits - 1) {
            support.push_back(lefts[__builtin_ctz(bits)]);

            int q = __builtin_ctz(bits);
            bool l = zero[lefts[q]], r = zero[rights[j]];
            if (l || r) {
                int &state = l ? (r ? both_bad : right_bad[j]) : left_bad[q];
                if (!state) state = t.cost(support) ? -1 : 1;
                if (state > 0) visit(base, 0);
            } else
                visit(base, 0);
            support.pop_back();
        }
        support.pop_back();
    }
    for (int j = 0; j < nl; j++) keys[classes[sig[j]]] = 0;
}
void walk(int todo, int met)
{
    if (!todo) {
        if (met == 3) finish();
        return;
    }
    for (int p : cand[__builtin_ctz(todo)]) {
        int z = mask[p] & L;
        if (z & ~todo) continue;
        support.push_back(p);
        walk(todo ^ z, met | (__builtin_popcount(z & 4130) >= 2 ? 1 : 0) |
                           (__builtin_popcount(z & 2320) >= 2 ? 2 : 0));
        support.pop_back();
    }
}
void setup(int bit)
{
    base = L | bit | extra;
    nl = nr = 0;
    for (int i = 0; i < N; i++) {
        if (mask[i] & 588) assert(!(mask[i] & 7475));
        if (mask[i] & 516) assert(!(mask[i] & 72));
        if (mask[i] & L) continue;
        if (mask[i] & bit) {
            assert(nl < 32);
            lefts[nl++] = i;
        }
        if (mask[i] & extra) {
            assert(nr < 32);
            rights[nr++] = i;
        }
    }
    Test &t = cache[base];
    t.setup(base);
    mt19937 rng(783);
    for (int i = 0; i < t.d; i++)
        for (int j = 0; j < t.d; j++)
            if (i != j) {
                int mul = rng() % 13;
                for (auto &w : t.weights) w[i] = (w[i] + mul * w[j]) % 13;
            }
    assert(nl <= 32 && nr <= 32 && t.d <= D - 10);
    for (int i = 0; i < t.d; i++) {
        for (int j = 0; j < nl; j++) tail[i][j] = t.weights[lefts[j]][i];
        for (int j = 0; j < nr; j++) tail[i][j + 32] = t.weights[rights[j]][i];
    }
    for (int i = 0; i < N; i++) {
        zero[i] = true;
        for (int j = 0; j < t.d; j++)
            if (t.weights[i][j]) zero[i] = false;
    }
}
int main(int argc, char **argv)
{
    assert(argc == (D == 100 ? 4 : 3));
    int bit = stoi(argv[1]);
    assert((bit == 4 || bit == 512) && (stoi(argv[2]) == 64 || stoi(argv[2]) == 8));
    extra = stoi(argv[2]);

    for (int i = 1; i < 13; i++)
        for (int j = 1; j < 13; j++)
            if (i * j % 13 == 1) inv[i] = j;
    for (int i = 0; i < 28561; i++) {
        int k = 1;
        for (int v = i; v; v /= 13)
            if (v % 13) k = inv[v % 13];
        for (int v = i, u = 1; u < 28561; v /= 13, u *= 13)
            classes[i] = 13 * classes[i] + v % 13 * k % 13;
    }
    for (int i = 0; i < N; i++) {
        cin >> mask[i];
        if (D == 45) {
            int unused;
            cin >> unused;
        }
        for (int &v : z[i]) cin >> v;
        assert(cin);
        for (int j = 0; j < 13; j++)
            if (mask[i] >> j & 1) cand[j].push_back(i);
    }
#ifdef SIX
    ifstream rows(argv[3]);
    assert(rows);
    string line;
    while (getline(rows, line)) {
        istringstream is(line);
        int p, u;
        is >> u;
        assert(is && !(u & 716) && __builtin_popcount(u) == 6);
        support.clear();
        while (is >> p) support.push_back(p);
        if (u != L) {
            L = u;
            setup(bit);
        }
        finish();
    }
    assert(rows.eof());
#else
    setup(bit);
    walk(L, 0);
#endif
}
