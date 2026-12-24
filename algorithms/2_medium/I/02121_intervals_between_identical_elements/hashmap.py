class Solution:
    def getDistances(self, arr: list[int]) -> list[int]:
        hm = {}
        res = [0 for _ in range(len(arr))]

        for (i, v) in enumerate(arr):
            entity = hm.get(v)
            if entity != None:
                freq, sum_idx = entity
                res[i] += abs(freq * i - sum_idx)
                hm[v] = (freq + 1, sum_idx + i)
            else:
                hm[v] = (1, i)

        hm.clear()

        for (i, v) in reversed(list(enumerate(arr))):
            entity = hm.get(v)
            if entity != None:
                freq, sum_idx = entity
                res[i] += abs(freq * i - sum_idx)
                hm[v] = (freq + 1, sum_idx + i)
            else:
                hm[v] = (1, i)

        return res
