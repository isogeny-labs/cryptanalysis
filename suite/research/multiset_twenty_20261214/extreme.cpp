#include <array>
#include <vector>
#include <fstream>
#include <sstream>
#include <string>
#include <algorithm>
#include <cassert>
using namespace std;
using Row = array<unsigned short, 14>;
static vector<Row> rows;
static int K;
extern "C" void set_k(int n)
{
    rows.reserve(38000000);
    K = n;
}
extern "C" int loadfile(const char *path, int low)
{
    ifstream file(path);
    if (!file) return -1;
    string line;
    while (getline(file, line)) {
        istringstream in(line);
        int scope, i, k = 1;
        in >> scope;
        Row r{};
        r[0] = scope + 8192 * low;
        while (in >> i) {
            assert(k < 14);
            r[k++] = i + 1;
        }
        rows.push_back(r);
    }
    return rows.size();
}
extern "C" int cuts(const int *masks, const double *price, int *out)
{
    static double val[8192][296];
    static bool seen[8192];
    static double best[16384][296];
    static int idx[16384][296];
    fill_n(seen, 8192, false);
    vector<int> active;
    for (int i = 0; i < (int)rows.size(); i++) {
        auto &r = rows[i];
        int t = r[0], s = t % 8192;
        if (K && t == 8192 + 7475) continue;
        if (!seen[s]) {
            seen[s] = true;
            for (int j = 0; j <= 295; j++) {
                double v = j ? 0 : price[296 * 13];
                int u = j ? s & masks[j - 1] : 8191 ^ s;
                for (; u; u &= u - 1) v += price[13 * j + __builtin_ctz(u)];
                val[s][j] = v;
            }
            for (int a : {s, s + 8192}) {
                active.push_back(a);
                fill_n(best[a], 296, -1e-7);
                fill_n(idx[a], 296, -1);
            }
        }
        double c = val[s][0] - (t >> 13) * price[296 * 13 + 1] + (t == 8191) * price[296 * 13 + 2];
        for (int j = 1; j < 14 && r[j]; j++) c += val[s][r[j]];
        if (c >= -1e-7) continue;
        for (int j = 1; j < 14 && r[j]; j++) {
            int p = r[j];
            if (c < best[t][p]) best[t][p] = c, idx[t][p] = i;
        }
    }
    int n = 0;
    for (int t : active)
        for (int i : idx[t])
            if (i >= 0) {
                for (int j : rows[i]) out[n++] = j;
            }
    return n;
}
