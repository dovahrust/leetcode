inline static bool is_arithmetic(
    const int *restrict nums,
    const int lo, const int hi,
    bool *restrict seen
) {
    if (lo == hi || lo + 1 == hi) { return true; }

    int max = INT_MIN;
    int min = INT_MAX;

    for (int i = lo; i <= hi; i += 1) {
        max = MAX(max, nums[i]);
        min = MIN(min, nums[i]);
    }

    if (max == min) { return true; }

    const int diff_val = max - min;

    if (diff_val % (hi - lo) != 0) { return false; }

    const int diff_cons = diff_val / (hi - lo);

    for (int i = lo; i <= hi; i += 1) { seen[i - lo] = false; }

    for (int i = lo; i <= hi; i += 1) {
        const int unmap_idx = nums[i] - min;

        if ((unmap_idx % diff_cons) != 0) { return false; }

        const int map_idx = unmap_idx / diff_cons;

        if (seen[map_idx]) { return false; }

        seen[map_idx] = true;
    }

    return true;
}

/**
 * Note: The returned array must be malloced, assume caller calls free().
 */
bool* checkArithmeticSubarrays(int *nums, int nums_len, int *l, int l_len, int *r, int r_len, int *return_len) {
    bool *restrict seen = malloc((size_t)nums_len * sizeof(*seen));
    if (seen == NULL) { goto err; }

    bool *restrict res = malloc((size_t)l_len * sizeof(*res));
    if (res == NULL) { goto err_free_seen; }

    for (int i = 0; i < l_len; i += 1) {
        res[i] = is_arithmetic(nums, l[i], r[i], seen);
    }

    free(seen);
    *return_len = l_len;
    return res;

err_free_seen:
    free(seen);
err:
    *return_len = -1;
    return NULL;
}
