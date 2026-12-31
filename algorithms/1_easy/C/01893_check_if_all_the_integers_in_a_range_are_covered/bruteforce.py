class Solution:
    def isCovered(self, ranges: list[list[int]], l: int, r: int) -> bool:
        for i in range(l, r + 1):
            is_valid = False
            for [lo, hi] in ranges:
                if i >= lo and i <= hi:
                    is_valid = True
                    break
            if not is_valid:
                return False

        return True
