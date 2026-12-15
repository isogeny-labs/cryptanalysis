// Ambient coefficient operations only. No evaluation data enter this stage.
#include <algorithm>
#include <array>
#include <cassert>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <map>
#include <vector>
using namespace std;
constexpr int n = 455;
using Row = array<int, n>;
using Matrix = vector<Row>;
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

int read13(istream &in)
{
    int x = in.get();
    assert(x >= 0 && x < 13);
    return x;
}
void emit(ostream &out, const Row &v)
{
    for (int x : v) {
        assert(x >= 0 && x < 13);
        out.put(x);
    }
}
void add(Row &v, int c, const Row &b)
{
    for (int i = 0; i < n; i++) v[i] += c * b[i];
}
void reduce13(Row &a)
{
    for (int &x : a) x %= 13;
}
struct Span {
    Matrix piv = Matrix(n), witness = Matrix(n);
    int rank = 0;
    void insert(Row a, int source = -1)
    {
        Row b{};
        if (source >= 0) b[source] = 1;
        for (int i = n - 1; i >= 0; i--) {
            int c = a[i] % 13;
            if (!c) continue;
            if (!piv[i][i]) {
                int inv = 1;
                while (inv * c % 13 != 1) inv++;
                for (int j = 0; j <= i; j++) piv[i][j] = a[j] * inv % 13;
                if (source >= 0)
                    for (int j = 0; j < n; j++) witness[i][j] = b[j] * inv % 13;
                rank++;
                return;
            }
            add(a, 13 - c, piv[i]);
            if (source >= 0) add(b, 13 - c, witness[i]);
        }
    }
    int low(int count) const
    {
        int dim = 0;
        for (int i = 0; i < count; i++) dim += piv[i][i] != 0;
        return dim;
    }
};
const int H[] = {1, 8, 36, 116, 280, 455};
struct Algebra {
    vector<Word> basis;
    map<Word, Row> table;
    vector<pair<int, int>> parent;
    vector<Matrix> actions = vector<Matrix>(7);
    Algebra(string path)
    {
        ifstream in(path, ios::binary);
        map<Word, int> ix;
        for (int d = 0; d <= 6; d++) {
            for (auto w : words(7, d)) {
                int bit = in.get();
                assert(bit == 0 || bit == 1);
                auto &v = table[w];
                if (bit) {
                    ix[w] = basis.size();
                    v[basis.size()] = 1;
                    basis.push_back(w);
                } else
                    for (int &x : v) x = read13(in);
            }
            if (d <= 5) assert(int(basis.size()) == H[d]);
        }
        assert(in.get() == EOF);
        for (auto w : basis) {
            for (int j = 0; j < 7; j++) {
                auto m = w;
                m.insert(lower_bound(m.begin(), m.end(), j), j);
                actions[j].push_back(table.at(m));
            }
            if (!w.empty()) {
                int j = w.back();
                w.pop_back();
                parent.emplace_back(ix.at(w), j);
            }
        }
    }
    Row quartic(istream &in) const
    {
        Row q{};
        for (int d = 0; d <= 4; d++)
            for (auto w : words(3, d)) add(q, read13(in), table.at(w));
        reduce13(q);
        return q;
    }
    Matrix products(Row v, int d) const
    {
        Matrix result(H[d]);
        result[0] = v;
        for (int k = 1; k < H[d]; k++) {
            auto [p, j] = parent[k - 1];
            assert(p < k);
            for (int i = 0; i < n; i++)
                if (result[p][i]) add(result[k], result[p][i], actions[j][i]);
            reduce13(result[k]);
        }
        return result;
    }
};
struct Stream {
    uint64_t state;
    int draw()
    {
        uint64_t x = (state += 0x9e3779b97f4a7c15ULL);
        x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9ULL;
        x = (x ^ (x >> 27)) * 0x94d049bb133111ebULL;
        return (x ^ (x >> 31)) % 13;
    }
};
int main(int argc, char **argv)
{
    assert(argc == 2);
    string dir = argv[1];
    Algebra A(dir + "/draw7.bin");
    ofstream normal(dir + "/normal.bin", ios::binary);
    ifstream raw(dir + "/quartics.bin", ios::binary);
    ofstream cert(dir + "/flag.bin", ios::binary), cuts(dir + "/cuts.bin", ios::binary),
        trace(dir + "/search.csv");
    trace << "t,count,trial,quadratics,rank\n";
    cout << "t,rank,linear,quadratic,cubic,fourth,baseline,deficit,count,quads,trial,terms\n";
    for (int t = 0; t < 13; t++) {
        auto q = A.quartic(raw);
        assert(any_of(q.begin() + 36, q.begin() + 116, [](int x) { return x != 0; }));
        assert(all_of(q.begin() + 116, q.end(), [](int x) { return x == 0; }));
        emit(normal, q);
        auto products = A.products(q, 5);
        Span ideal;
        int base = 0;
        for (int i = 0; i < n; i++) {
            ideal.insert(products[i], i);
            if (i == 35) base = ideal.rank;
        }
        int linear = ideal.low(8), quad = ideal.low(36), cube = ideal.low(116),
            fourth = ideal.low(280);
        cerr << "flag " << t << " " << ideal.rank << " " << linear << " " << quad << " " << cube
             << " " << fourth << " " << base << endl;
        assert(!linear && cube > quad);
        Matrix low;
        for (int i = 0; i < 116; i++)
            if (ideal.piv[i][i]) {
                emit(cert, ideal.piv[i]);
                emit(cert, ideal.witness[i]);
                low.push_back(ideal.piv[i]);
            }
        Stream rand{uint64_t(772 + t)};
        bool done = false;
        for (int count = 1; count <= 6 && !done; count++) {
            int nq = min(quad, count);
            if (280 * nq + 116 * (count - nq) < ideal.rank) continue;
            for (int trial = 1; trial <= 64; trial++) {
                Span recovered;
                Matrix rows;
                int terms = 0;
                for (int i = 0; i < count; i++) {
                    Row row{};
                    for (int j = 0; j < (i < nq ? quad : cube); j++) add(row, rand.draw(), low[j]);
                    reduce13(row);
                    rows.push_back(row);
                    for (int x : row) terms += x != 0;
                    for (auto &v : A.products(row, i < nq ? 4 : 3)) recovered.insert(v);
                }
                trace << t << "," << count << "," << trial << "," << nq << "," << recovered.rank
                      << endl;
                if (recovered.rank == ideal.rank) {
                    for (auto &v : rows) emit(cuts, v);
                    cout << t << "," << ideal.rank << "," << linear << "," << quad << "," << cube
                         << "," << fourth << "," << base << "," << ideal.rank - base << "," << count
                         << "," << nq << "," << trial << "," << terms << endl;
                    done = true;
                    break;
                }
            }
        }
        assert(done);
    }
    assert(raw.get() == EOF);
}
