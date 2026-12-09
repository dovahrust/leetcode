static inline int calc_sum(const int *restrict nums, const size_t len) {
    int sum = 0;
    for (size_t i = 0; i < len; i += 1) {
        assert(nums[i] >= 0 && INT_MAX - sum >= nums[i]);
        sum += nums[i];
    }
    return sum;
}

bool canPartition(const int *restrict nums, const int len) {
    assert(nums != NULL && len > 0);
    const int sum = calc_sum(nums, len);

    if ((sum & 1) == 1) { return false; }

    const int half = sum / 2;
    int max_num = 0;

    for (int i = 0; i < len; i += 1) { max_num = MAX(max_num, nums[i]); }

    // max_num > half can't fit in either side (all nums are positive).
    if (max_num > half) { return false; }

    // sum == 2*half, so if max_num == half the rest sums to half too
    if (max_num == half) { return true; }

    
    bool *restrict dp = calloc((size_t)half + 1, sizeof(*dp));
    assert(dp != NULL);
    dp[half] = true;
    bool res = false;

    for (int i = 0; i < len; i += 1) {
        const int num = nums[i];

        for (int j = 0; j <= half - num; j += 1) {
            dp[j] |= dp[j + num];
        }

        if (dp[0]) {
            res = true;
            goto cleanup;
        }
    }

cleanup:
    free(dp);
    return res;
}
