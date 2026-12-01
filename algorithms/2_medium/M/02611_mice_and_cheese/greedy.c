static int cmp(const void *a_ptr, const void *b_ptr) {
    const int a = *(const int*)a_ptr;
    const int b = *(const int*)b_ptr;

    return (a > b) - (a < b);
}

int miceAndCheese(const int *reward1, int len, const int *reward2, int len2, const int k) {
    int *restrict diff = malloc((size_t)len * sizeof(*diff));
    assert(diff != NULL);

    for (int i = 0; i < len; i += 1) { diff[i] = reward1[i] - reward2[i]; }

    qsort(diff, (size_t)len, sizeof(*diff), cmp);

    int res = 0;

    for (int i = 0; i < len; i += 1) { res += reward2[i]; }

    for (int i = len - k; i < len; i += 1) { res += diff[i]; }

    free(diff);
    return res;
}
