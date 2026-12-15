// Emit first, rank separately. Input contains no site values.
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
using Row = array<int, N>;
using Word = vector<int>;
Row read_row(istream &f)
{
    Row r;
    for (auto &x : r) {
        x = f.get();
        assert(x >= 0 && x < 13);
    }
    return r;
}
struct Actions {
    vector<Row> nf = vector<Row>(4960);
    int dest[29][N];
    Actions(istream &f)
    {
        vector<Word> w(1);
        map<Word, int> index;
        for (int i = 0; i < 465; i++)
            for (int j = i ? w[i].back() : 0; j < 29; j++) {
                Word v = w[i];
                v.push_back(j);
                index[v] = w.size();
                w.push_back(v);
            }
        assert(w.size() == 4960);
        bool omit[465] = {};
        for (int i = 0; i < 10; i++) {
            int j = f.get();
            j += 256 * f.get();
            assert(30 <= j && j < 465 && !omit[j]);
            omit[j] = true;
        }
        int col = 0;
        for (int i = 0; i < 4960; i++) {
            if (i >= 465 || omit[i]) {
                nf[i] = read_row(f);
                continue;
            }
            nf[i][col] = 1;
            for (int j = 0; j < 29; j++) {
                Word v = w[i];
                v.push_back(j);
                sort(v.begin(), v.end());
                dest[j][col] = index.at(v);
            }
            col++;
        }
        assert(col == N);
    }
    Row step(const Row &v, int j) const
    {
        Row y{};
        for (int i = 0; i < N; i++) {
            auto &a = nf[dest[j][i]];
            for (int k = 0; k < N; k++) y[k] += v[i] * a[k];
        }
        for (int &x : y) x %= 13;
        return y;
    }
};
struct Span {
    vector<Row> piv = vector<Row>(N);
    int rank = 0, linear = 0;
    void insert(Row v)
    {
        for (int i = N - 1; i >= 0; i--) {
            if (!v[i]) continue;
            auto &p = piv[i];
            if (!p[i]) {
                int inv = 1;
                while (inv * v[i] % 13 != 1) inv++;
                for (int j = 0; j <= i; j++) p[j] = inv * v[j] % 13;
                rank++;
                linear += (i < 30);
                return;
            }
            int c = 13 - v[i];
            for (int j = 0; j <= i; j++) v[j] = (v[j] + c * p[j]) % 13;
        }
    }
};
int main(int argc, char **argv)
{
    assert(argc == 4 || argc == 5);
    string d = argv[1], mode = argv[2];
    int shift = stoi(argv[3]);
    assert(0 <= shift && shift < 17);
    ifstream f(d + "/input.bin", ios::binary);
    Actions a(f);
    if (mode == "emit") {
        assert(argc == 5);
        int length = stoi(argv[4]);
        assert(length > 0 && length <= 15);
        ofstream out(d + "/rows.bin", ios::binary);
        for (int t = 0; t < 13; t++) {
            auto q = read_row(f);
            for (int k = 0; k < length; k++) {
                int j = 12 + (shift + k - 1 + 17) % 17;
                auto r = k ? a.step(a.step(q, j), j) : q;
                assert(any_of(r.begin() + 30, r.end(), [](int x) { return x != 0; }));
                for (int x : r) out.put(x);
            }
        }
        assert(f.get() == EOF);
    } else {
        assert(mode == "rank");
        ifstream rows(d + "/rows.bin", ios::binary);
        ofstream report(d + "/ranks.csv");
        report << "t,k,r2,l2,r3,l3,terms\n";
        for (int t = 0; t < 13; t++) {
            Span b, c;
            int nnz = 0;
            for (int k = 1; k <= 15; k++) {
                auto r = read_row(rows);
                nnz += count_if(r.begin(), r.end(), [](int x) { return x != 0; });
                b.insert(r);
                c.insert(r);
                for (int j = 0; j < 29; j++) c.insert(a.step(r, j));
                report << t << "," << k << "," << b.rank << "," << b.linear << "," << c.rank << ","
                       << c.linear << "," << nnz << "\n";
            }
        }
        assert(rows.get() == EOF);
    }
}
