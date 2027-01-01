int waysToMakeFair(const int *restrict nums, const int len) {
    int64_t total_sum_odd = 0;
    int64_t total_sum_even = 0;

    for (int i = 0; i < len; i += 1) {
        if ((i & 1) == 1) {
            total_sum_odd += nums[i];
        } else {
            total_sum_even += nums[i];
        }
    }

    int64_t curr_sum_odd = 0;
    int64_t curr_sum_even = 0;
    int  cnt = 0;

    for (int i = 0; i < len; i += 1) {
        const int64_t l_odd = curr_sum_odd;
        const int64_t l_eve = curr_sum_even;

        const int64_t r_odd = total_sum_odd - l_odd - ((i & 1) == 1 ? nums[i] : 0);
        const int64_t r_eve = total_sum_even - l_eve - ((i & 1) == 0 ? nums[i] : 0);

        if (r_eve + l_odd == r_odd + l_eve) {
            cnt += 1;
        }

        if ((i & 1) == 1) {
            curr_sum_odd += nums[i];
        } else {
            curr_sum_even += nums[i];
        }
    }

    return cnt;
}
