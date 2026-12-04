bool canJump(const int *restrict nums, const int len) {
    assert(nums != NULL && len > 0);
    int max = 0;

    for (int i = 0; i < len - 1; i += 1) {
        max = MAX(max, nums[i] + i);

        if (max <= i) { return false; }
    }

    return true;
}
