// Independent primal check on all monomials, without projecting to heads.
#include <algorithm>
#include <cassert>
#include <fstream>
#include <iostream>
#include <map>
#include <numeric>
#include <vector>
using namespace std;
using Word = vector<int>;
using Row = vector<unsigned>;
struct Relation {
    int head;
    vector<pair<int, int>> entries;
    bool keep;
};

class Rows
{
    vector<Row> piv;

  public:
    int rank = 0;
    explicit Rows(int n) : piv(n) {}
    bool extend(Row row)
    {
        for (int i = int(row.size()) - 1; i >= 0; i--) {
            unsigned c = row[i] % 13;
            if (!c) continue;
            if (piv[i].empty()) {
                unsigned inv = 1;
                while (c * inv % 13 != 1) inv++;
                row.resize(i + 1);
                for (auto &x : row) x = x % 13 * inv % 13;
                piv[i] = move(row);
                rank++;
                return true;
            }
            for (int j = 0; j < i; j++) row[j] += piv[i][j] * (13 - c);
        }
        return false;
    }
};

void verify(string path, int width, int D)
{
    ifstream in(path + ".bin", ios::binary), sel(path + ".sel", ios::binary);
    vector<Word> mon;
    vector<int> accepted;
    vector<Relation> rel;
    map<Word, int> id;
    for (int d = 0; d <= D; d++) {
        int old = rel.size(), previous = mon.size();
        // Generate each degree by appending a last letter.
        auto append = [&](Word w) {
            int h = mon.size();
            id.emplace(w, h);
            mon.push_back(w);
            int b = in.get();
            assert(b == 0 || b == 1);
            if (b) {
                accepted.push_back(h);
                return;
            }
            int bit = sel.get();
            assert(bit == 0 || bit == 1);
            Relation r{h, {{h, 1}}, bit == 1};
            for (int i = 0; i < 455; i++) {
                int x = in.get();
                assert(x >= 0 && x < 13);
                if (x) r.entries.emplace_back(accepted.at(i), 13 - x);
            }
            rel.push_back(move(r));
        };
        if (!d)
            append({});
        else
            for (int k = 0; k < previous; k++)
                if (int(mon[k].size()) == d - 1) {
                    Word base = mon[k];
                    for (int j = base.empty() ? 0 : base.back(); j < width; j++) {
                        auto w = base;
                        w.push_back(j);
                        append(w);
                    }
                }
        if (!old) {
            for (auto &r : rel) assert(r.keep);
            cout << "0 0\n";
            continue;
        }
        Rows span(mon.size());
        for (int i = 0; i < old; i++)
            for (int j = width - 1; j >= 0; j--) {
                Row row(mon.size());
                for (auto [k, c] : rel[i].entries) {
                    auto w = mon[k];
                    w.push_back(j);
                    sort(w.begin(), w.end());
                    row[id.at(w)] = c;
                }
                span.extend(move(row));
            }
        cout << span.rank << " ";
        auto insert = [&](int i) {
            Row row(mon.size());
            for (auto [k, c] : rel[i].entries) row[k] = c;
            return span.extend(move(row));
        };
        for (int i = old - 1; i >= 0; i--) insert(i);
        cout << span.rank << "\n";
        vector<int> order(rel.size() - old);
        iota(order.begin(), order.end(), old);
        stable_sort(order.begin(), order.end(),
                    [&](int i, int j) { return rel[i].entries.size() < rel[j].entries.size(); });
        for (int i : order) {
            bool added = insert(i);
            assert(added == rel[i].keep);
        }
        assert(span.rank == int(rel.size()));
    }
    assert(in.get() == EOF && sel.get() == EOF);
}
int main(int argc, char **argv)
{
    assert(argc == 2);
    string name;
    int w, D;
    while (cin >> name >> w >> D) verify(string(argv[1]) + "/" + name, w, D);
}
