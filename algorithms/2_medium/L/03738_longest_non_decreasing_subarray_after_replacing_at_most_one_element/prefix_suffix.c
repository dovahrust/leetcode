int longestSubarray(const int *restrict nums, const int len) {
    if (len <= 2) { return len; }

    int j = 0;
    int pref = 0;
    int res = 0;
    for (int i = 0; i < len; i += 1) {
        // j = endpoint of the longest non-decreasing run starting at i+1
        // (clamped to [i+1, len-1]). Monotone across iterations: we only
        // ever extend j, never rescan, so total while-loop work is O(n).
        j = MAX(j, MIN(i + 1, len -1));

        while (j + 1 < len && nums[j] <= nums[j + 1]) {
            j += 1;
        }

        const int suff = j - i;

        res = MAX(res, pref + 1);
        res = MAX(res, 1 + suff);

        if (i > 0 && i + 1 < len && nums[i - 1] <= nums[i + 1]) {
            res = MAX(res, pref + 1 + suff);
        }

        if (i > 0 && nums[i - 1] <= nums[i]) {
            pref += 1;
        } else {
            pref = 1;
        }
    }

    return res;
}
