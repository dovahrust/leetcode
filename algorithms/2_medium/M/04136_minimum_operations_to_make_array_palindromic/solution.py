class Solution:
    def find_parents(self, parents, v) -> int:
        if v not in parents:
            parents[v] = v
            return v

        p = parents[v]

        while p != v:
            pp = parents[p]
            parents[v] = pp
            v = pp
            p = parents[pp]

        return v

    def minOperations(self, nums: list[int]) -> int:
        n = len(nums)

        if n <= 1:
            return 0

        lo = 0
        hi = n - 1
        cnt = 0
        parents = {}

        while lo < hi:
            p1 = self.find_parents(parents, nums[lo])
            p2 = self.find_parents(parents, nums[hi])

            lo += 1
            hi -= 1

            if p1 == p2:
                continue

            parents[p1] = p2
            cnt += 1

        return cnt
