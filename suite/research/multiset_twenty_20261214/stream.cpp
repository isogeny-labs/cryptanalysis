// Scan every support once and check all conditional prices simultaneously.
#include <algorithm>
#include <array>
#include <cassert>
#include <charconv>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

using I = long long;
constexpr int L = 7475, N = 295;
int mask[N];
struct Table {
    I fee = 0, gamma = 0, unit = 1000000, bonus = 0;
    I miss[8192]{}, weight[N][13]{};
    int common;
    explicit Table(int k, I extra, const string &path) : bonus(extra), common(k)
    {
        ifstream in(path);
        assert(in);
        string label;
        int bit;
        I x;
        while (in >> label >> bit >> x) {
            assert(-1000000000LL <= x && x <= 1000000000LL);
            if (label == "fee")
                fee = x;
            else if (label == "gamma")
                gamma = x;
            else if (label == "unit")
                unit = x;
            else if (label == "miss")
                miss[bit] = x;
            else
                weight[stoi(label)][__builtin_ctz(bit)] = x;
        }
        assert(in.eof());
    }
};
int main(int argc, char **argv)
{
    assert(argc == 2);
    ifstream masks(argv[1]);
    for (int &x : mask) {
        masks >> x;
        assert(masks);
    }
    int lanes;
    cin >> lanes;
    assert(lanes > 0 && lanes <= 8);
    vector<Table> tables;
    tables.reserve(lanes);
    for (int t = 0; t < lanes; t++) {
        string name;
        int k;
        I sign;
        cin >> k >> sign >> name;
        tables.emplace_back(k, sign, name);
    }
    using Vec = array<I, 8>;
    struct Costs {
        Vec base{};
        array<Vec, N> site{};
    };
    vector<int> index(8192, -1);
    vector<Costs> costs;
    string path;
    int low, expected;
    while (cin >> low >> expected) {
        getline(cin >> ws, path);
        ifstream f(path);
        assert(f);
        string line;
        Vec least;
        least.fill(1LL << 60);
        int count = 0;
        while (getline(f, line)) {
            const char *q = line.data(), *end = q + line.size();
            auto read = [&]() {
                int n;
                while (q < end && *q == ' ') ++q;
                auto result = from_chars(q, end, n);
                assert(result.ec == errc());
                q = result.ptr;
                return n;
            };
            int scope = read();
            assert(scope > 0 && scope < 8192);
            if (index[scope] < 0) {
                index[scope] = int(costs.size());
                auto &c = costs.emplace_back();
                for (int t = 0; t < lanes; t++) {
                    const auto &a = tables[t];
                    c.base[t] = a.fee + (scope == 8191 ? a.bonus : 0);
                    for (int b = 8191 ^ scope; b; b &= b - 1) c.base[t] += a.miss[b & -b];
                    for (int p = 0; p < N; p++)
                        for (int b = mask[p] & scope; b; b &= b - 1)
                            c.site[p][t] += a.weight[p][__builtin_ctz(b)];
                }
            }
            const auto &c = costs[index[scope]];
            Vec v = c.base;
            int seen = 0;
            while (q < end) {
                int p = read();
                assert(0 <= p && p < N);
                int hit = mask[p] & scope;
                assert(hit && !(hit & seen));
                seen |= hit;
                for (int t = 0; t < lanes; t++) v[t] += c.site[p][t];
            }
            assert(seen == scope);
            for (int t = 0; t < lanes; t++) {
                if (tables[t].common == 2 && __builtin_popcount(scope & L) < 7) continue;
                I excess = v[t];
                if (low) {
                    if ((scope & L) == L) excess += tables[t].gamma;
                    excess -= tables[t].unit;
                }
                assert(excess >= 0);
                least[t] = min(least[t], excess);
            }
            ++count;
        }
        assert(f.eof() && count == expected);
        cout << path.substr(path.find_last_of('/') + 1) << ' ' << count;
        for (int t = 0; t < lanes; t++) cout << ' ' << (least[t] == (1LL << 60) ? -1 : least[t]);
        cout << endl;
    }
}
