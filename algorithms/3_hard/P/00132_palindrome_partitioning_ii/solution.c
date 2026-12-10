#define ISIZE_MAX PTRDIFF_MAX

typedef ptrdiff_t isize;

int minCut(const char *restrict s) {
    if (s == NULL || s[0] == '\0') { return -1; }

    const isize len = (isize)strlen(s);
    isize *restrict cnts = malloc((size_t)(len + 1) * sizeof(*cnts));

    if (cnts == NULL) { return -2; }

    for (isize i = 0; i < len; i += 1) { cnts[i] = ISIZE_MAX; }

    cnts[len] = 0;

    for (isize i = len - 1; i >= 0; i -= 1) {
        for (isize offset = 0; offset <= 1; offset += 1) {
            isize lo = i;
            isize hi = i + offset;

            while (lo >= 0 && hi < len && s[lo] == s[hi]) {
                cnts[lo] = MIN(cnts[lo], 1 + cnts[hi + 1]);
                lo -= 1;
                hi += 1;
            }
        }
    }

    const int res = (int)(cnts[0] - 1);
    free(cnts);
    return res;
}
