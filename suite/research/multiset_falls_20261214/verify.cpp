// Independent evaluation route. No input quartic rules are used.
#include <algorithm>
#include <array>
#include <cassert>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;
constexpr int n = 455;
using Row = array<int, n>;
using Matrix = vector<Row>;
Row read_row(istream &s)
{
    Row r;
    for (int &x : r) {
        x = s.get();
        assert(0 <= x && x < 13);
    }
    return r;
}
int dot(const Row &a, const Row &b)
{
    int v = 0;
    for (int i = 0; i < n; i++) v += a[i] * b[i];
    return v % 13;
}
// Leftmost pivots on the site-by-word matrix.
vector<int> eliminate(Matrix &a, int width)
{
    vector<int> piv;
    int size = a.size();
    for (int i = 0; i < width && (int)piv.size() < size; i++) {
        int k = piv.size(), j = k;
        while (j < size && !a[j][i]) j++;
        if (j == size) continue;
        swap(a[k], a[j]);
        int inv = 1;
        while (inv * a[k][i] % 13 != 1) inv++;
        for (int l = i; l < width; l++) a[k][l] = a[k][l] * inv % 13;
        for (j = 0; j < size; j++) {
            if (j == k || !a[j][i]) continue;
            int b = 13 - a[j][i];
            for (int l = i; l < width; l++) a[j][l] = (a[j][l] + b * a[k][l]) % 13;
        }
        piv.push_back(i);
    }
    return piv;
}
int main(int argc, char **argv)
{
    assert(argc == 2);
    string dir = argv[1];
    ifstream mul(dir + "/multiples.bin", ios::binary), ker(dir + "/kernels.bin", ios::binary);
    ifstream ev(dir + "/evaluation.bin", ios::binary);
    ofstream audit(dir + "/independent.csv");
    audit << "t,cap,r0,r1,r2,r3\n";
    Matrix b(n);
    for (auto &v : b) v = read_row(ev);
    Matrix square = b;
    assert(eliminate(square, n).size() == n);
    int total = 0;
    for (int t = 0; t < 13; t++) {
        auto q = read_row(ev);
        Matrix fiber, joined;
        for (int i = 0; i < n; i++) {
            if (!q[i]) fiber.push_back(b[i]);
            Row r{};
            for (int j = 0; j < 91; j++) {
                r[j] = b[i][j];
                r[91 + j] = q[i] * b[i][j] % 13;
            }
            joined.push_back(r);
        }
        // This one direct-sum test covers all nested prefixes up to cap five.
        assert(eliminate(joined, 182).size() == 182);
        for (int j = 0; j < n; j++) {
            auto v = read_row(mul);
            for (int i = 0; i < n; i++) assert(dot(b[i], v) == q[i] * b[i][j] % 13);
        }
        int square = 13;
        for (int j = 0; j < 12; j++) {
            Matrix test = fiber;
            for (auto &row : test) {
                assert(row[square] == row[j + 1] * row[j + 1] % 13);
                row[13] = row[square];
            }
            assert(eliminate(test, 14).size() == 14);
            square += 12 - j;
        }
        assert(square == 91);
        auto piv = eliminate(fiber, n);
        int m = fiber.size();
        assert((int)piv.size() == m && 13 < m && m < 91);
        bool basic[n] = {};
        for (int j : piv) basic[j] = true;
        for (int j = 0; j < n; j++) {
            if (basic[j]) continue;
            Row v{};
            v[j] = 1;
            for (int i = 0; i < m; i++) v[piv[i]] = (13 - fiber[i][j]) % 13;
            assert(v == read_row(ker));
            total++;
        }
        for (int cap = 3; cap <= 5; cap++)
            audit << t << "," << cap << ",0,0,0," << (cap == 3 ? 1 : cap == 4 ? 13 : 91) << "\n";
        audit << t << ",6";
        for (int width : {1, 13, 91, 455})
            audit << ","
                  << width - count_if(piv.begin(), piv.end(), [=](int p) { return p < width; });
        audit << "\n";
    }
    assert(ev.get() == EOF && mul.get() == EOF && ker.get() == EOF);
    cout << "verified " << 13 * n * n << " multiple evaluations and " << total
         << " canonical rows\n";
}
