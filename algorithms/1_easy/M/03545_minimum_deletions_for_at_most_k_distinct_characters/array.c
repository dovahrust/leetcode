static int cmp(const void *a_ptr, const void *b_ptr) {
    const size_t a = *(const size_t *)a_ptr;
    const size_t b = *(const size_t *)b_ptr;

    return (a < b) - (a > b);
}

int minDeletion(const char *restrict s, const int k) {
    const size_t len = strlen(s);
    size_t freqs[256] = { 0 };

    if (k >= 256) { return 0; }

    if (k <= 0) { return (int)len; }

    for (size_t i = 0; i < len; i += 1) {
        freqs[(uint8_t)s[i]] += 1;
    }

    qsort(freqs, 256, sizeof(*freqs), cmp);

    size_t res = 0;

    for (size_t i = (size_t)k; i < 256; i += 1) { res += freqs[i]; }

    return (int)res;
}
