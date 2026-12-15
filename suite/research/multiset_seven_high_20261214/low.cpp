#include <sstream>
constexpr int D = 100;
#include "restricted.hpp"
using I = long long;
struct Rate {
    int fiber, site;
    I diff;
    bool operator<(const Rate &y) const { return diff < y.diff; }
};
struct Table {
    I base[8192]{}, cost[295][13]{};
    vector<Rate> cheap;
    Table(string file)
    {
        ifstream f(file);
        string a;
        int b;
        I n, fee = 0, unit = 0, miss[13]{};
        while (f >> a >> b >> n) {
            assert(abs(n) <= 1000000000LL);
            if (a == "fee")
                fee = n;
            else if (a == "unit")
                unit = n;
            else if (a == "miss")
                miss[__builtin_ctz(b)] = n;
            else
                cost[stoi(a)][__builtin_ctz(b)] = n;
        }
        assert(f.eof() && unit > 0);
        for (int s = 0; s < 8192; s++) {
            base[s] = fee - unit;
            for (int i = 0; i < 13; i++)
                if (!(s >> i & 1)) base[s] += miss[i];
        }
        for (int i : {2, 3, 6, 9})
            for (int j = 0; j < 295; j++)
                if (mask[j] >> i & 1) {
                    assert(!(mask[j] & 7475));
                    I d = cost[j][i] - miss[i];
                    if (d < 0) cheap.push_back({i, j, d});
                }
        sort(cheap.begin(), cheap.end());
    }
};
int main(int argc, char **argv)
{
    assert(argc >= 3);
    for (int i = 1; i < 13; i++)
        for (int j = 1; j < 13; j++)
            if (i * j % 13 == 1) inv[i] = j;
    for (int p = 0; p < N; p++) {
        cin >> mask[p];
        for (auto &x : z[p]) cin >> x;
        assert(cin);
    }
    vector<Table> tables;
    for (int i = 2; i < argc; i++) tables.emplace_back(argv[i]);
    long long count = 0, checked = 0;
    for (int i = 0; i < 8; i++) {
        string line;
        ifstream f(string(argv[1]) + "/six" + to_string(i));
        assert(f);
        int prev = -1;
        vector<array<I, N>> charges(tables.size());
        while (getline(f, line)) {
            istringstream is(line);
            int s, p;
            is >> s;
            assert(is && !(s & ~7475) && __builtin_popcount(s) == 6);
            Col r;
            int seen = 0;
            while (is >> p) {
                assert(p >= 0 && p < N);
                int a = mask[p] & s;
                assert(a && !(a & seen));
                seen |= a;
                r.push_back(p);
            }
            assert(seen == s);
            if (prev != s) {
                for (int k = 0; k < (int)tables.size(); k++)
                    for (int j = 0; j < N; j++) {
                        I c = 0;
                        for (int a = mask[j] & s; a; a &= a - 1)
                            c += tables[k].cost[j][__builtin_ctz(a)];
                        charges[k][j] = c;
                    }
                prev = s;
            }
            for (int k = 0; k < (int)tables.size(); k++) {
                auto &t = tables[k];
                I c = t.base[s];
                for (int j : r) c += charges[k][j];
                assert(c >= 0);
                // A new selection replaces just one miss. Only negative differences can violate the
                // bound.
                for (auto e : t.cheap) {
                    if (c + e.diff >= 0) break;
                    int u = s | (1 << e.fiber);
                    if (cache[u].d < 0) cache[u].setup(u);
                    r.push_back(e.site);
                    assert(cache[u].cost(r) > 0);
                    checked++;
                    r.pop_back();
                }
            }
            count++;
        }
        assert(f.eof());
    }
    assert(count == 3362532);
    cout << count << " projections; " << checked << " excluded extensions\n";
}
