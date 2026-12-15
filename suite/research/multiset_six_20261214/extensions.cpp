#include <sstream>
constexpr int D = 100;
#include "restricted.hpp"

// Each input is an exact cover of six large fibers that passes the
// restricted degree-nine test. Neither new fiber meets a large fiber.
int main(int argc, char **argv)
{
    assert(argc == 4);
    const int a = stoi(argv[1]), b = stoi(argv[2]);
    assert((a == 4 && b == 512) || (a == 8 && b == 64));
    for (int i = 1; i < 13; ++i)
        for (int j = 1; j < 13; ++j)
            if (i * j % 13 == 1) inv[i] = j;

    Col left, right;
    for (int i = 0; i < N; ++i) {
        cin >> mask[i];
        for (int &v : z[i]) cin >> v;
        assert(cin);
        if (mask[i] & (a | b)) assert(!(mask[i] & 7475));
        if (mask[i] & a) left.push_back(i);
        if ((mask[i] & b) && !(mask[i] & a)) right.push_back(i);
    }

    ifstream in(argv[3]);
    assert(in);
    string line;
    while (getline(in, line)) {
        istringstream is(line);
        int s, j;
        is >> s;
        assert(is && !(s & ~7475) && __builtin_popcount(s) == 6);
        Col row;
        while (is >> j) row.push_back(j);
        auto &one = cache[s | a], &both = cache[s | a | b];
        if (one.d < 0) one.setup(s | a);
        if (both.d < 0) both.setup(s | a | b);

        auto emit = [&]() {
            if (both.cost(row)) return;
            cout << (s | a | b);
            for (int x : row) cout << ' ' << x;
            cout << '\n';
        };
        for (int i : left) {
            row.push_back(i);
            if (!one.cost(row)) {
                if (mask[i] & b) {
                    // This shared site already supplies the second selection.
                    emit();
                } else {
                    for (int k : right) {
                        row.push_back(k);
                        emit();
                        row.pop_back();
                    }
                }
            }
            row.pop_back();
        }
    }
    assert(in.eof());
}
