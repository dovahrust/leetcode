class Solution:
    def minimumRefill(self, plants: list[int], capacity_a: int, capacity_b: int) -> int:
        n = len(plants)
        lo = 0
        hi = n - 1
        cnt = 0
        a = capacity_a
        b = capacity_b

        while lo < hi:
            if a < plants[lo]:
                cnt += 1
                a = capacity_a

            a -= plants[lo]

            if b < plants[hi]:
                cnt += 1
                b = capacity_b

            b -= plants[hi]

            lo += 1
            hi -= 1

        if lo == hi:
            mx = max(a, b)

            if plants[lo] > mx:
                cnt += 1

        return cnt
