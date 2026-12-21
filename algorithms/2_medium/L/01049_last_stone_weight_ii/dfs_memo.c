static int dfs(
    const int curr,
    const int *restrict stones, const size_t stones_len, const size_t idx,
    bool *restrict seen, const size_t cols
) {
    if (idx == stones_len) { return ABS(curr);}

    if (seen[idx * cols + ((size_t)ABS(curr))]) { return INT_MAX; } 

    seen[idx * cols + ((size_t)ABS(curr))] = true;

    const int a = dfs(curr + stones[idx], stones, stones_len, idx + 1, seen, cols);
    const int b = dfs(curr - stones[idx], stones, stones_len, idx + 1, seen, cols);

    return MIN(a, b);
}

int lastStoneWeightII(const int *restrict stones, const int stones_len) {
    int sum = 0;

    for (int i = 0; i < stones_len; i += 1) { sum += stones[i]; }

    const size_t rows = (size_t)stones_len;
    const size_t cols = (size_t)(sum + 1);
    bool *restrict seen = calloc(rows * cols, sizeof(*seen));

    if (seen == NULL) { return -1; }

    const int res = dfs(0, stones, (size_t)stones_len, 0, seen, cols);
    free(seen);
    return res;
}
