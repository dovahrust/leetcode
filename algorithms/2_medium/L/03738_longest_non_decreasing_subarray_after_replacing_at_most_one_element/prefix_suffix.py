class Solution:
    def longestSubarray(self, nums: List[int]) -> int:
        n = len(nums)

        if n <= 2:
            return n

        j = 0
        pref = 0
        res = 0
        for i in range(n):
            # j = endpoint of the longest non-decreasing run starting at i+1
            # (clamped to [i+1, len-1]). Monotone across iterations: we only
            # ever extend j, never rescan, so total while-loop work is O(n).
            j = max(j, min(i + 1, n - 1));

            while j + 1 < n and nums[j] <= nums[j + 1]:
                j += 1

            suff = j - i

            res = max(res, pref + 1, 1 + suff)

            if i > 0 and i + 1 < n and nums[i - 1] <= nums[i + 1]:
                res = max(res, pref + 1 + suff)

            if i > 0 and nums[i - 1] <= nums[i]:
                pref += 1
            else:
                pref = 1

        return res
