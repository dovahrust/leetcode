long long subArrayRanges(const int *restrict nums, const int len) {
    int64_t res = 0;

    for (int i = 0; i < len; i += 1) {
        int64_t max = nums[i];
        int64_t min = nums[i];

        for (int j = i; j < len; j += 1) {
            max = MAX(max, nums[j]);
            min = MIN(min, nums[j]);

            res += (max - min);
        }
    }

    return res;
}
