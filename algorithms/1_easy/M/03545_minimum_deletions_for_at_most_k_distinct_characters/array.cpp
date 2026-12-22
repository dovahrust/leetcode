class Solution {
public:
    static int minDeletion(const string& s, const int k) {
        if (k >= 256) { return 0; }

        if (k <= 0) { return static_cast<int>(s.size()); }

        size_t freqs[256] = { 0 };

        for (const char ch : s) {
            freqs[static_cast<size_t>(ch)] += 1;
        }

        sort(freqs, freqs + 256, [](const size_t a, const size_t b) {
            return a > b;
        });

        return reduce(freqs + static_cast<size_t>(k), freqs + 256, 0);
    }
};
