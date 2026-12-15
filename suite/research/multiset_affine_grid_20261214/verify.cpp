// Evaluation audit on all sorted triples, independent of the tensor algebra.
#include <algorithm>
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
constexpr int n = 455;
using Row = array<int, n>;
using Triple = array<int, 3>;
using Word = vector<int>;
int mod(int x) { return (x % 13 + 13) % 13; }
int read_value()
{
    int x = cin.get();
    assert(x >= 0 && x < 13);
    return x;
}
Row read_row()
{
    Row a;
    for (auto &x : a) x = read_value();
    return a;
}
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
int eval(const Word &w, const vector<int> &vars)
{
    int z = 1;
    for (auto i : w) z = z * vars[i] % 13;
    return z;
}
int dot(const Row &a, const Row &b)
{
    int total = 0;
    for (int i = 0; i < n; i++) total += a[i] * b[i];
    return total % 13;
}
int determinant(vector<Row> a)
{
    int det = 1;
    for (int i = 0; i < n; i++) {
        int k = i;
        while (k < n && !a[k][i]) k++;
        assert(k < n);
        if (i != k) {
            swap(a[i], a[k]);
            det = mod(-det);
        }
        det = det * a[i][i] % 13;
        int inv = 1;
        while (inv * a[i][i] % 13 != 1) inv++;
        for (int j = i + 1; j < n; j++) {
            int c = a[j][i] * inv % 13;
            for (int h = i; h < n; h++) a[j][h] = mod(a[j][h] - c * a[i][h]);
        }
    }
    return det;
}
int orbit(Word e, const vector<int> &point)
{
    int total = 0;
    do {
        int y = 1;
        for (int i = 0; i < 3; i++)
            for (int j = 0; j < e[i]; j++) y = y * point[i] % 13;
        total += y;
    } while (next_permutation(e.begin(), e.end()));
    return total % 13;
}

// Incremental elimination in coefficient coordinates.
struct Span {
    vector<Row> piv = vector<Row>(n);
    int rank = 0;
    void insert(Row a)
    {
        for (int i = 0; i < n; i++) {
            if (!a[i]) continue;
            auto &p = piv[i];
            if (!p[i]) {
                int inv = 1;
                while (inv * a[i] % 13 != 1) inv++;
                for (int j = i; j < n; j++) p[j] = a[j] * inv % 13;
                rank++;
                return;
            }
            int c = 13 - a[i];
            for (int j = i; j < n; j++) a[j] = (a[j] + c * p[j]) % 13;
        }
    }
};

int weight(const Row &r) { return n - count(r.begin(), r.end(), 0); }
using Column = array<unsigned char, 435>;
// Directly count changed coefficients using scaled columns of the old table.
void neighbors(const vector<Row> &a, const vector<int> &frame, const vector<int> &off,
               const vector<Row> &rules)
{
    vector<Row> h;
    for (int j = 0; j < 30; j++) {
        Row b = a[frame[j]];
        b[30 + j] = 1;
        h.push_back(b);
    }
    for (int j = 0; j < 30; j++) {
        int i = j;
        while (i < 30 && !h[i][j]) i++;
        assert(i < 30);
        swap(h[i], h[j]);
        int inv = 1;
        while (inv * h[j][j] % 13 != 1) inv++;
        for (int &x : h[j]) x = x * inv % 13;
        for (int k = 0; k < 30; k++)
            if (k != j) {
                int c = h[k][j];
                for (int l = 0; l < 60; l++) h[k][l] = mod(h[k][l] - c * h[j][l]);
            }
    }
    vector<array<Column, 13>> scaled(n);
    for (int i = 0; i < n; i++)
        for (int c = 0; c < 13; c++)
            for (int k = 0; k < 435; k++) scaled[i][c][k] = rules[k][i] * c % 13;
    int legal = 0, best = 1000000, ties = 0;
    for (int j = 0; j < 30; j++) {
        Row d{};
        for (int k = 0; k < 30; k++) d[k] = h[k][30 + j];
        for (int k = 0; k < 425; k++) d[30 + k] = mod(-dot(d, a[off[k]]));
        for (int p = 30; p < n; p++)
            if (d[p]) {
                legal++;
                int delta = weight(a[frame[j]]) - weight(a[off[p - 30]]);
                for (int i = 0; i < n; i++)
                    if (i != p && d[i]) {
                        const auto &x = scaled[i][d[p]], &y = scaled[p][d[i]];
                        int change = 0;
                        for (int k = 0; k < 435; k++) change += (x[k] != y[k]) - (x[k] != 0);
                        delta += change;
                    }
                best = min(delta, best);
                ties += delta == 0;
            }
    }
    assert(best >= 0 && legal == 10976);
    cerr << "legal, best delta, ties: " << legal << " " << best << " " << ties << endl;
}
int main()
{
    vector<Word> pool, all;
    for (int i = 2; i <= 6; i++)
        for (auto w : words(3, i)) pool.push_back(w);
    for (int i = 0; i <= 2; i++)
        for (auto w : words(29, i)) all.push_back(w);
    auto orbits = words(5, 3);
    assert(pool.size() == 80 && all.size() == 465 && orbits.size() == 35);
    vector<vector<int>> forms;
    for (int i = 0; i < 26; i++) {
        vector<int> f(i < 9 ? 52 : 80);
        for (auto &x : f) x = read_value();
        forms.push_back(f);
    }

    vector<int> frame(30), off;
    for (auto &x : frame) {
        int hi = cin.get();
        x = hi * 256 + cin.get();
    }
    for (int i = 0; i < n; i++)
        if (find(frame.begin(), frame.end(), i) == frame.end()) off.push_back(i);
    assert(off.size() == 425);
    vector<Row> rules(435), defs(425), projection(35), constraints(13), targets(13);
    vector<array<int, 29>> mixed(425);
    for (auto &r : rules) r = read_row();
    for (auto &r : mixed)
        for (int &x : r) x = read_value();
    for (auto ptr : {&defs, &projection, &constraints, &targets})
        for (auto &row : *ptr) row = read_row();
    assert(cin.get() == EOF);
    vector<Row> matrix, a;
    vector<int> weights;
    Row supports{};
    int terms = 103285 + 425;
    for (const auto &p : words(13, 3)) {
        int x = p[0], y = p[1], z = p[2], i = matrix.size();
        vector<int> vars{mod(x + y + z), mod(x * y + x * z + y * z), mod(x * y * z)};
        for (const auto &form : forms) {
            int h = 0;
            for (int k = 0; k < (int)form.size(); k++) h += form[k] * eval(pool[k], vars);
            vars.push_back(h % 13);
        }
        Row row;
        for (int j = 0; j < n; j++) row[j] = eval(all[j], vars);

        matrix.push_back(row);
        Row b{};
        copy_n(row.begin(), 30, b.begin());
        a.push_back(b);
        weights.push_back(weight(b) - 1);
        for (int j = 0; j < 425; j++) {
            assert(dot(defs[j], row) == (off[j] == i));
            if (off[j] == i) {
                b[30 + j] = 1;
                terms += weights.back();
                for (int k = 0; k < 29; k++) assert(mixed[j][k] == vars[k]);
            }
        }
        for (int j = 0; j < 435; j++) {
            int y = eval(all[30 + j], vars);
            assert(dot(rules[j], b) == y);
            supports[j] += y != 0;
        }
        for (int j = 0; j < 35; j++) assert(dot(projection[j], b) == orbit(orbits[j], p));
        for (int t = 0; t < 13; t++) assert(dot(constraints[t], b) == targets[t][i]);
    }
    assert(determinant(matrix) == 5);
    sort(weights.begin(), weights.end());
    int lower = 103285 + 425;
    for (int j = 0; j < 425; j++) lower += weights[j];
    auto degree = [](int i) { return i < 3 ? 1 : i < 12 ? 5 : 6; };
    for (int j = 0; j < 435; j++) {
        auto &w = all[30 + j];
        int m = 15 - max(6, degree(w[0]) + degree(w[1]));
        int bound = m * (m - 1) * (m - 2) / 6;
        assert(425 - count(rules[j].begin() + 30, rules[j].end(), 0) >= bound);
        lower += min(supports[j], 1 + bound);
        terms += weight(rules[j]);
    }
    cerr << "terms, lower: " << terms << " " << lower << endl;
    assert(terms == 293715);
    neighbors(a, frame, off, rules);
    cout << "t,n,rank,terms\n";
    for (int t = 0; t < 13; t++) {
        auto q = constraints[t];
        Span s;
        s.insert(q);
        for (int i = 0; i < 29; i++) {
            Row v{};
            v[i + 1] = q[0];
            for (int j = 0; j < 435; j++) {
                auto &w = all[30 + j];
                if (i != w[0] && i != w[1]) continue;
                int c = q[1 + w[0] + w[1] - i];
                for (int k = 0; k < n; k++) v[k] = (v[k] + c * rules[j][k]) % 13;
            }
            for (int j = 0; j < 425; j++) v[30 + j] = (v[30 + j] + q[30 + j] * mixed[j][i]) % 13;
            s.insert(v);
        }
        for (int j = 0; j < 425; j++) {
            Row v{};
            int c = q[0] + q[30 + j];
            for (int i = 0; i < 29; i++) c += q[1 + i] * mixed[j][i];
            v[30 + j] = c % 13;
            s.insert(v);
        }
        int m = weight(targets[t]);
        assert(s.rank == m && m > 1 && m < n - 1);
        cout << t << "," << n - m << "," << m << "," << weight(q) << "\n";
    }
}
