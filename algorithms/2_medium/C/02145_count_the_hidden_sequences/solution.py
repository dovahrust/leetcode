class Solution:
    def numberOfArrays(self, differences: list[int], lower: int, upper: int) -> int:
        max_allowed_range = upper - lower + 1
        mn = 0
        mx = 0
        curr = 0

        for d in differences:
            curr += d
            mn = min(mn, curr)
            mx = max(mx, curr)

            if mx - mn + 1 > max_allowed_range:
                return 0

        curr_range = mx - mn + 1

        return max_allowed_range - curr_range + 1
