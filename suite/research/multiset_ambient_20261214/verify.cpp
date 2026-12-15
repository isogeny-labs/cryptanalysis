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
int main()
{
    vector<Word> pool, basis;
    for (int i = 2; i <= 5; i++)
        for (auto w : words(3, i)) pool.push_back(w);
    for (int i = 0; i <= 3; i++)
        for (auto w : words(12, i)) basis.push_back(w);
    auto fourth = words(12, 4), orbits = words(5, 3);
    assert(pool.size() == 52 && basis.size() == n && fourth.size() == 1365 && orbits.size() == 35);
    vector<vector<int>> forms(9, vector<int>(52));
    for (auto &form : forms)
        for (auto &x : form) x = read_value();
    vector<Row> rules(1365), projection(35), constraints(13), targets(13);
    for (auto ptr : {&rules, &projection, &constraints, &targets})
        for (auto &row : *ptr) row = read_row();
    assert(cin.get() == EOF);
    vector<Row> matrix;
    for (const auto &p : words(13, 3)) {
        int x = p[0], y = p[1], z = p[2];
        vector<int> vars{mod(x + y + z), mod(x * y + x * z + y * z), mod(x * y * z)};
        for (const auto &form : forms) {
            int h = 0;
            for (int k = 0; k < 52; k++) h += form[k] * eval(pool[k], vars);
            vars.push_back(h % 13);
        }
        Row row;
        for (int i = 0; i < n; i++) row[i] = eval(basis[i], vars);
        for (int i = 0; i < 1365; i++) assert(dot(rules[i], row) == eval(fourth[i], vars));
        for (int i = 0; i < 35; i++) assert(dot(projection[i], row) == orbit(orbits[i], p));
        for (int t = 0; t < 13; t++) assert(dot(constraints[t], row) == targets[t][matrix.size()]);
        matrix.push_back(row);
    }
    assert(matrix.size() == n);
    cout << "evaluation determinant " << determinant(matrix) << "\n";
}
