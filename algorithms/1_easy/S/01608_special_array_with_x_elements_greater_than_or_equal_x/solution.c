static int cmp(const void *a_ptr, const void *b_ptr) {
    const int a = *(const int*)a_ptr;
    const int b = *(const int*)b_ptr;

    return (a > b) - (a < b);
}

int specialArray(int *nums, int n) {
    qsort(nums, (size_t)n, sizeof(*nums), cmp);

    if (n <= nums[0]) { return n; }

    for (int i = 1; i < n; i += 1) {
        const int v = n - i;

        if (v <= nums[i] && v > nums[i - 1]) { return v; }
    }

    return -1;
}
