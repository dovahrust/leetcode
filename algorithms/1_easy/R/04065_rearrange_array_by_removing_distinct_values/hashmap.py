class Solution:
    def rearrangeArray(self, nums: list[int]) -> list[int]:
        freqs = Counter(nums)
        keys = sorted(freqs.keys())
        max_freq = max(freqs.values())
        res = []

        for _ in range(max_freq):
            for k in keys:
                if freqs[k] > 0:
                    freqs[k] -= 1
                    res.append(k)

        return res
