// Normal form in the fixed ambient algebra. No site data.
#include <algorithm>
#include <array>
#include <cassert>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>
using namespace std;
constexpr int N = 455;
using Word = vector<int>;
using Row = array<int, N>;
Row read_row(istream &s)
{
    Row a;
    for (int &x : a) {
        x = s.get();
        assert(x >= 0 && x < 13);
    }
    return a;
}
struct Actions {
    vector<Row> rules;
    int dest[12][N];
    vector<pair<int, int>> parent;
    Actions(istream &s) : rules(1365)
    {
        for (auto &r : rules) r = read_row(s);
        vector<Word> w(1);
        map<Word, int> index;
        for (int i = 0; i < N; i++) {
            int start = i ? w[i].back() : 0;
            for (int j = start; j < 12; j++) {
                Word next = w[i];
                next.push_back(j);
                index[next] = w.size();
                w.push_back(next);
                parent.emplace_back(i, j);
            }
        }
        assert(w.size() == 1820);
        for (int j = 0; j < 12; j++)
            for (int i = 0; i < N; i++) {
                Word v = w[i];
                v.push_back(j);
                sort(v.begin(), v.end());
                dest[j][i] = index.at(v);
            }
    }
    Row step(const Row &r, int j) const
    {
        Row v{};
        for (int i = 0; i < N; i++) {
            int k = dest[j][i];
            if (k < N)
                v[k] += r[i];
            else {
                auto &b = rules[k - N];
                for (int h = 0; h < N; h++) v[h] += r[i] * b[h];
            }
        }
        for (int &x : v) x %= 13;
        return v;
    }
};
struct Basis {
    vector<Row> piv = vector<Row>(N);
    int low = 0, total = 0;
    void insert(Row v)
    {
        for (int i = N - 1; i >= 0; i--) {
            if (!v[i]) continue;
            auto &p = piv[i];
            if (!p[i]) {
                int inv = 1;
                while (inv * v[i] % 13 != 1) inv++;
                for (int j = 0; j <= i; j++) p[j] = inv * v[j] % 13;
                total++;
                low += (i < 91);
                return;
            }
            int c = 13 - v[i];
            for (int j = 0; j <= i; j++) v[j] = (v[j] + c * p[j]) % 13;
        }
    }
    void dump(ostream &out)
    {
        for (int j = 0; j < N; j++)
            if (piv[j][j]) {
                for (int i = j + 1; i < N; i++)
                    if (piv[i][j]) {
                        int c = 13 - piv[i][j];
                        for (int k = 0; k <= j; k++) piv[i][k] = (piv[i][k] + c * piv[j][k]) % 13;
                    }
                for (int x : piv[j]) out.put(x);
            }
    }
};
int main(int argc, char **argv)
{
    assert(argc == 3 || argc == 4);
    string d = argv[1], mode = argv[2];
    ifstream input(d + "/input.bin", ios::binary);
    Actions a(input);
    if (mode == "emit") {
        ifstream words(d + "/words.bin", ios::binary);
        vector<Word> list(33);
        for (auto &w : list) {
            int k = words.get();
            assert(k >= 0 && k <= 3);
            while (k--) {
                int x = words.get();
                assert(x >= 0 && x < 12);
                w.push_back(x);
            }
        }
        assert(words.get() == EOF && list[0].empty());
        assert(argc == 4);
        int kmax = stoi(argv[3]);
        assert(kmax > 0 && kmax <= 33);
        list.resize(kmax);
        ofstream rows(d + "/rows.bin", ios::binary), stats(d + "/cost.csv");
        stats << "t,k,steps,terms\n";
        for (int t = 0; t < 13; t++) {
            map<Word, Row> cache;
            cache[Word{}] = read_row(input);
            int nnz = 0, k = 0;
            for (auto &w : list) {
                Word prefix;
                for (int x : w) {
                    Word next = prefix;
                    next.push_back(x);
                    if (!cache.count(next)) cache.emplace(next, a.step(cache.at(prefix), x));
                    prefix = next;
                }
                auto &r = cache.at(w);
                assert(any_of(r.begin() + 91, r.end(), [](int x) { return x != 0; }));
                for (int x : r) {
                    rows.put(x);
                    nnz += x != 0;
                }
                stats << t << "," << ++k << "," << cache.size() - 1 << "," << nnz << "\n";
            }
        }
        assert(input.get() == EOF);
    } else {
        assert(mode == "rank");
        ifstream rows(d + "/rows.bin", ios::binary);
        ofstream f(d + "/ranks.csv"), four(d + "/four.bin", ios::binary),
            five(d + "/five.bin", ios::binary);
        f << "t,k,d3,q3,d4,q4,d5,q5\n";
        for (int t = 0; t < 13; t++) {
            Basis b, c, e;
            for (int k = 1; k <= 33; k++) {
                vector<Row> p{read_row(rows)};
                b.insert(p[0]);
                c.insert(p[0]);
                if (k <= 5) e.insert(p[0]);
                for (int i = 1; i < (k <= 5 ? 91 : 13); i++) {
                    auto [prev, j] = a.parent[i - 1];
                    p.push_back(a.step(p[prev], j));
                    if (i < 13) c.insert(p[i]);
                    if (k <= 5) e.insert(p[i]);
                }
                f << t << "," << k << "," << b.total << "," << b.low << "," << c.total << ","
                  << c.low << "," << e.total << "," << e.low << "\n";
            }
            c.dump(four);
            e.dump(five);
        }
        assert(rows.get() == EOF);
    }
}
