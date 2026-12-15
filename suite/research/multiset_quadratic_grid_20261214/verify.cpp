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

// Incremental column ranks in evaluation coordinates, left-to-right.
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
Row times(const Row &a, const Row &b)
{
    Row v;
    for (int i = 0; i < n; i++) v[i] = a[i] * b[i] % 13;
    return v;
}
int main()
{
    vector<Word> pool, all;
    for (int i = 2; i <= 6; i++)
        for (auto w : words(3, i)) pool.push_back(w);
    for (int i = 0; i <= 3; i++)
        for (auto w : words(29, i)) all.push_back(w);
    auto orbits = words(5, 3);
    assert(pool.size() == 80 && all.size() == 4960 && orbits.size() == 35);
    vector<vector<int>> forms;
    for (int i = 0; i < 26; i++) {
        vector<int> f(i < 9 ? 52 : 80);
        for (auto &x : f) x = read_value();
        forms.push_back(f);
    }
    vector<Row> rules(4505), projection(35), constraints(13 * 15), targets(13);
    for (auto ptr : {&rules, &projection, &constraints, &targets})
        for (auto &row : *ptr) row = read_row();
    assert(cin.get() == EOF);
    vector<Row> matrix, linear(30);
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
        for (int j = 0; j < 30; j++) linear[j][i] = row[j];
        for (int j = 0; j < 4505; j++) assert(dot(rules[j], row) == eval(all[n + j], vars));
        for (int j = 0; j < 35; j++) assert(dot(projection[j], row) == orbit(orbits[j], p));
        for (int t = 0; t < 13; t++)
            for (int k = 0; k < 15; k++) {
                int m = k ? vars[11 + k] * vars[11 + k] : 1;
                assert(dot(constraints[15 * t + k], row) == targets[t][i] * m % 13);
            }
        matrix.push_back(row);
    }
    assert(matrix.size() == n);
    cerr << "evaluation determinant " << determinant(matrix) << "\n";
    cout << "t,k,r2,l2,r3,l3,terms\n";
    for (int t = 0; t < 13; t++) {
        auto &q = targets[t];
        Row mask{};
        for (int j = 0; j < n; j++) mask[j] = q[j] == 0;
        int size = count(mask.begin(), mask.end(), 1);
        Span direct, joined, fiber, base, baseJoined;
        for (auto &v : linear) {
            joined.insert(v);
            baseJoined.insert(v);
            fiber.insert(times(mask, v));
        }
        assert(fiber.rank == min(30, size));
        if (size > 30)
            for (int j = 1; j < 30; j++) {
                Span trial = fiber;
                trial.insert(times(mask, times(linear[j], linear[j])));
                assert(trial.rank == 31);
            }
        int terms = 0;
        for (int k = 0; k < 15; k++) {
            auto v = k ? times(q, times(linear[12 + k], linear[12 + k])) : q;
            base.insert(v);
            baseJoined.insert(v);
            for (auto &x : linear) {
                auto col = times(v, x);
                direct.insert(col);
                joined.insert(col);
            }
            auto &row = constraints[15 * t + k];
            assert(any_of(row.begin() + 30, row.end(), [](int x) { return x; }));
            terms += count_if(row.begin(), row.end(), [](int x) { return x; });
            cout << t << "," << k + 1 << "," << base.rank << "," << base.rank + 30 - baseJoined.rank
                 << "," << direct.rank << "," << direct.rank + 30 - joined.rank << "," << terms
                 << "\n";
        }
    }
}
