int minimumAverageDifference(const int *restrict nums, const int len) {
    if (len == 0) { return -1; }

    int64_t r_sum = 0;
    for (int i = 0; i < len; i += 1) { r_sum += nums[i]; }

    int64_t l_sum = 0;
    int64_t min_abs_diff = INT64_MAX;
    int min_abs_diff_pos = -1;
    for (int i = 0; i < len; i += 1) {
        l_sum += nums[i];
        r_sum -= nums[i];

        const int64_t l_mean = l_sum / (i + 1);
        const int64_t r_mean = (i == len - 1) ? 0 : r_sum / (len - 1 - i);

        const int64_t abs_diff = ABS(l_mean - r_mean);

        if (abs_diff < min_abs_diff) {
            min_abs_diff = abs_diff;
            min_abs_diff_pos = i; 
        }
    }

    return min_abs_diff_pos;
}
