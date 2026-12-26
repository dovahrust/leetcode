int digArtifacts(
    const int n,
    int **artifacts, const int artifacts_len, const int *artifacts_cols_data,
    int **dig, const int dig_len, const int* dig_cols_data
) {
    assert(n >= 1 && n <= 1000);
    bool *restrict grid = calloc((size_t)n * (size_t)n, sizeof(*grid));

    if (grid == NULL) { exit(1); }

    for (int idx = 0; idx < dig_len; idx += 1) {
        const int i = dig[idx][0];
        const int j = dig[idx][1];
        grid[i * n + j] = true;
    }

    int cnt = 0;

    // No two artifacts will overlap.
    // O(n^2) at worst case.
    for (int idx = 0; idx < artifacts_len; idx += 1) {
        const int i1 = artifacts[idx][0];
        const int j1 = artifacts[idx][1];

        const int i2 = artifacts[idx][2];
        const int j2 = artifacts[idx][3];

        for (int i = i1; i <= i2; i += 1) {
            for (int j = j1; j <= j2; j += 1) {
                if (!grid[i * n + j]) {
                    goto continue_main_loop;
                }
            }
        }

        cnt += 1;

    continue_main_loop:
        continue;
    }

    free(grid);
    return cnt;
}
