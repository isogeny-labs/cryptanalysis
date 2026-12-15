// Enumerate supports after reserving the first 41 entries. The input table
// contains each site mask, a padding field and the degree-ten dual column.
#include <sstream>
constexpr int D = 45;
#include "../multiset_packing_20261214/restricted.hpp"

int used[N], scope;
Col candidates[13], sites;

void visit(int left, int heavy) {
    if (!(left & 4130) && !(heavy & 1)) return;
    if (!(left & 2320) && !(heavy & 2)) return;
    if (!left) {
        if (!cache[scope].cost(sites)) {
            cout << scope;
            for (int p : sites) cout << ' ' << p;
            cout << '\n';
        }
        return;
    }
    for (int p : candidates[__builtin_ctz(left)]) {
        int hit = scope & mask[p];
        if (hit & (used[p] | ~left)) continue;
        int flags = (__builtin_popcount(hit & 4130) >= 2 ? 1 : 0)
                  | (__builtin_popcount(hit & 2320) >= 2 ? 2 : 0);
        sites.push_back(p);
        visit(left ^ hit, heavy | flags);
        sites.pop_back();
    }
}

int main(int argc, char **argv) {
    assert(argc == 2);
    ios::sync_with_stdio(false);
    for (int i = 1; i < 13; ++i)
        for (int j = 1; j < 13; ++j)
            if (i*j % 13 == 1) inv[i] = j;
    ifstream rows(argv[1]);
    string line;
    assert(rows);
    for (int j = 0; j <= 41; ++j) {
        getline(rows, line);
        assert(rows);
        if (!j) continue;
        istringstream in(line);
        for (int t = 0; t < 13; ++t) {
            int p;
            in >> p;
            assert(in && p >= -1 && p < N);
            if (p >= 0) used[p] |= 1 << t;
        }
    }
    for (int p = 0; p < N; ++p) {
        int pad;
        cin >> mask[p] >> pad;
        for (int &v : z[p]) cin >> v;
        assert(cin && !(used[p] & ~mask[p]));
        for (int t = 0; t < 13; ++t)
            if ((mask[p] >> t) & 1) candidates[t].push_back(p);
    }
    for (int small : {200, 516, 72}) {
        scope = 7475 | small;
        cache[scope].setup(scope);
        visit(scope, 0);
    }
}
