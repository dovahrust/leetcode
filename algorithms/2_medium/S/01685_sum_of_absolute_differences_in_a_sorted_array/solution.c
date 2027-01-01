

/**
 * Note: The returned array must be malloced, assume caller calls free().
 */
int* getSumAbsoluteDifferences(const int *nums, const int n, int *return_len){
    int *restrict res = malloc((size_t)n * sizeof(*res));

    if (res == NULL) {
        *return_len = -1;
        return NULL;
    }

    int64_t sum_r = 0;
    for (int i = 0; i < n; i += 1) { sum_r += nums[i]; }

    int64_t sum_l = 0;

    for (int i = 0; i < n; i += 1) {
        const int64_t  num = nums[i];
        sum_r -= num;
        const int64_t w_r = n - (i + 1);
        const int64_t w_l = i;

        const int64_t min_sum_r = w_r * num;
        const int64_t max_sum_l = w_l * num;

        const int64_t diff = (sum_r - min_sum_r) + (max_sum_l - sum_l);
        res[i] = (int)diff;

        sum_l += num;
    }

    *return_len = n;
    return res;
}
