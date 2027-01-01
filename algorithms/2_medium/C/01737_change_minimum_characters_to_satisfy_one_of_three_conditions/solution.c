inline static void init_freqs(size_t *restrict freqs, const char *s, const size_t s_len) {
    for (size_t i = 0; s[i] != '\0'; i += 1) {
        freqs[(unsigned char)s[i]] += 1;
    }
}

inline static size_t calc_condition3(
    const size_t *restrict freqs1,
    const size_t *restrict freqs2,
    const size_t total
) {
    size_t res = SIZE_MAX;

    for (size_t i = (size_t)'a'; i <= (size_t)'z'; i += 1) {
        res = MIN(res, total - (freqs1[i] + freqs2[i]));
    }

    return res;
}

inline static size_t calc_condition_less(
    const size_t *restrict freqs1,
    const size_t *restrict freqs2,
    const size_t total
) {
    size_t suff1 = 0;
    size_t pref2 = freqs2[(size_t)'a'];

    for (size_t i = (size_t)'b'; i <= (size_t)'z'; i += 1) {
        suff1 += freqs1[i];
    }

    size_t res = SIZE_MAX;

    for (size_t i = (size_t)'b'; i <= (size_t)'z'; i += 1) {
        res = MIN(res, total - (suff1 + pref2));
        suff1 -= freqs1[i];
        pref2 += freqs2[i];
    }

    return res;
}

int minCharacters(char *a, char *b) {
    const size_t a_len = strlen(a);
    const size_t b_len = strlen(b);
    const size_t total = a_len + b_len;

    size_t freqs_a[256] = { 0 };
    size_t freqs_b[256] = { 0 };

    init_freqs(freqs_a, a, a_len);
    init_freqs(freqs_b, b, b_len);

    size_t min_cost = calc_condition3(freqs_a, freqs_b, total);

    min_cost = MIN(min_cost, calc_condition_less(freqs_a, freqs_b, total));
    min_cost = MIN(min_cost, calc_condition_less(freqs_b, freqs_a, total));

    return (int)min_cost;
}
