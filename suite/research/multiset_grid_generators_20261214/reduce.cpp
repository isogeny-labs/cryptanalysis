// Incremental elimination with coefficient witnesses, modulo 13.
#include <algorithm>
#include <array>
#include <cassert>
#include <fstream>
#include <iostream>
#include <map>
#include <numeric>
#include <vector>
using namespace std;
constexpr int n = 455;
using Row = array<int, n>;
struct Pivot {
    Row v{}, rep{};
};
void add(Row &a, const Row &b, int c)
{
    for (int k = 0; k < n; k++) a[k] = (a[k] + c * b[k]) % 13;
}
struct Basis {
    vector<Pivot> p = vector<Pivot>(n);
    int rank = 0;
    bool insert(Row a, Row &rep)
    {
        for (int i = 0; i < n; i++)
            if (a[i]) {
                auto &b = p[i];
                if (!b.v[i]) {
                    int inv = 1;
                    while (inv * a[i] % 13 != 1) inv++;
                    add(b.v, a, inv);
                    add(b.rep, rep, 13 - inv);
                    b.rep[rank++] = inv;
                    return true;
                }
                int c = a[i];
                add(a, b.v, 13 - c);
                add(rep, b.rep, c);
            }
        return false;
    }
};
using Word = vector<int>;
vector<Word> words(int width, int degree, int first = 0)
{
    if (degree == 0) return {Word{}};
    vector<Word> out;
    for (int i = first; i < width; i++) {
        for (auto w : words(width, degree - 1, i)) {
            w.insert(w.begin(), i);
            out.push_back(w);
        }
    }
    return out;
}

using V = vector<int>;
struct Space {
    vector<V> piv;
    int rank = 0;
    explicit Space(int m) : piv(m) {}
    void insert(V v)
    {
        for (int i = 0; i < (int)v.size(); i++) {
            int c = v[i] % 13;
            if (!c) continue;
            if (piv[i].empty()) {
                int inv = 1;
                while (inv * c % 13 != 1) inv++;
                for (int k = i; k < (int)v.size(); k++) v[k] = v[k] % 13 * inv % 13;
                piv[i] = move(v);
                rank++;
                return;
            }
            // At most 4495 additions of size at most 144 before reduction.
            for (int k = i + 1; k < (int)v.size(); k++) v[k] += (13 - c) * piv[i][k];
        }
    }
};
struct Rule {
    Word head;
    Row rep;
    int weight;
};

// Once the basis is full precompute the images of the site indicators.
vector<Row> inverse(Basis &b)
{
    vector<Row> dual(n);
    for (int i = 0; i < n; i++) {
        Row v{};
        v[i] = 1;
        bool independent = b.insert(v, dual[i]);
        assert(!independent);
    }
    return dual;
}
Row convert(const Row &v, const vector<Row> &dual)
{
    Row out{};
    for (int i = 0; i < n; i++)
        if (v[i])
            for (int j = 0; j < n; j++) out[j] += v[i] * dual[i][j];
    for (int &x : out) x %= 13;
    return out;
}

void run(string dir, string name, int D, int width)
{
    vector<Row> vars(width);
    for (auto &v : vars)
        for (auto &x : v) {
            x = cin.get();
            assert(x >= 0 && x < 13);
        }
    ofstream table(dir + "/" + name + ".bin", ios::binary),
        selection(dir + "/" + name + ".sel", ios::binary);
    Basis b;
    vector<Word> accepted;
    vector<Rule> rules;
    vector<Row> dual;
    int prev = 0;
    for (int d = 0; d <= D; d++) {
        int start = rules.size(), terms = 0;
        if (d == D) {
            assert(b.rank == n);
            dual = inverse(b);
        }
        for (auto word : words(width, d)) {
            Row v;
            v.fill(1);
            for (int i : word)
                for (int j = 0; j < n; j++) v[j] = v[j] * vars[i][j] % 13;
            Row rep{};
            if (d == D)
                rep = convert(v, dual);
            else if (b.insert(v, rep)) {
                accepted.push_back(word);
                table.put(1);
                continue;
            }
            table.put(0);
            int weight = 1;
            for (int x : rep) {
                table.put(x);
                weight += x != 0;
            }
            terms += weight;
            rules.push_back({word, rep, weight});
        }
        int end = rules.size(), m = end - start;
        // Project onto rejected monomials. Current heads in decreasing
        // (support,index) order, then earlier heads for the full products.
        V order(m);
        iota(order.begin(), order.end(), start);
        sort(order.begin(), order.end(), [&](int i, int j) {
            return make_pair(rules[i].weight, i) > make_pair(rules[j].weight, j);
        });
        Space top(m), pure(end);
        if (start) {
            map<Word, int> index;
            for (int i = 0; i < m; i++) index[rules[order[i]].head] = i;
            for (int i = 0; i < start; i++) index[rules[i].head] = m + i;
            for (int j = 0; j < width; j++) {
                auto project = [&](Word w) {
                    w.insert(lower_bound(w.begin(), w.end(), j), j);
                    auto it = index.find(w);
                    return it == index.end() ? -1 : it->second;
                };
                V dest;
                for (auto w : accepted) dest.push_back(project(w));
                for (int i = 0; i < start; i++) {
                    V row(end);
                    int k = project(rules[i].head);
                    if (k >= 0) row[k] = 1;
                    for (int h = 0; h < (int)dest.size(); h++)
                        if (dest[h] >= 0) row[dest[h]] = (13 - rules[i].rep[h]) % 13;
                    if (i >= prev) top.insert(V(row.begin(), row.begin() + m));
                    pure.insert(move(row));
                }
            }
        }
        V keep(m, 1);
        int cost = terms;
        for (int i = 0; i < m; i++)
            if (!top.piv[i].empty()) {
                keep[order[i] - start] = 0;
                cost -= rules[order[i]].weight;
            }
        for (int x : keep) selection.put(x);
        cout << name << "," << width << "," << d << "," << b.rank << "," << end << "," << m << ","
             << top.rank << "," << width * (start - prev) - top.rank << "," << pure.rank << ","
             << width * start - pure.rank << "," << start + top.rank << ","
             << width * start - top.rank << "," << m - top.rank << "," << terms << "," << cost
             << endl;
        prev = start;
    }
    assert(table && selection);
}
int main(int argc, char **argv)
{
    assert(argc == 2);
    string name;
    int D, w;
    cout << "case,width,d,eval,kernel,new_heads,top_rank,top_null,pure_rank,pure_null,lift_rank,"
            "lift_null,keep,terms,cost\n";
    while (cin >> name >> D >> w) {
        assert(cin.get() == '\n');
        run(argv[1], name, D, w);
    }
}
