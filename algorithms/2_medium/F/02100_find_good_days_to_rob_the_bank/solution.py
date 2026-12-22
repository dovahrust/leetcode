class Solution:
    def goodDaysToRobBank(self, security: list[int], time: int) -> list[int]:
        n = len(security)

        if time == 0:
            return list(range(n))

        if n < 2 * time + 1:
            return []

        is_valids = [True for _ in range(n)]
        is_valids[0] = False
        is_valids[n - 1] = False

        pref = 1
        for i in range(1, n):
            if security[i - 1] >= security[i]:
                pref += 1
            else:
                pref = 1

            is_valids[i] &= (pref > time)

        suff = 1
        for i in range(n - 2, -1, -1):
            if security[i] <= security[i + 1]:
                suff += 1
            else:
                suff = 1

            is_valids[i] &= (suff > time)

        return [i for i in range(n) if is_valids[i]]
