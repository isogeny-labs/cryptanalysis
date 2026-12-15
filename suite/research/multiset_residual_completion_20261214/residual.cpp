// Test every remaining scope containing fiber 2 and both possible scopes
// on the thirteen other entries. The masks are regenerated from determinants.
#include <sstream>
constexpr int D = 45;
#include "../multiset_packing_20261214/restricted.hpp"

constexpr int large = 7475, usual = 7675;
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
        int hit = mask[p] & scope;
        if (hit & (used[p] | ~left)) continue;
        int flags = (__builtin_popcount(hit & 4130) >= 2 ? 1 : 0)
                  | (__builtin_popcount(hit & 2320) >= 2 ? 2 : 0);
        sites.push_back(p);
        visit(left ^ hit, heavy | flags);
        sites.pop_back();
    }
}

int main() {
    for (int i = 1; i < 13; ++i)
        for (int j = 1; j < 13; ++j)
            if (i*j % 13 == 1) inv[i] = j;
    for (int p = 0; p < N; ++p) {
        cin >> mask[p] >> used[p];
        for (int &a : z[p]) cin >> a;
        assert(cin);
        for (int j = 0; j < 13; ++j)
            if (mask[p] >> j & 1) candidates[j].push_back(p);
    }
    for (scope = large; scope < 8192; ++scope) {
        if ((scope & large) != large || (!(scope & 4) && scope != usual && scope != (usual | 512))) continue;
        cache[scope].setup(scope);
        visit(scope, 0);
    }
}
