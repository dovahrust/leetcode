MIN_YEAR = 1950
MAX_YEAR = 2050
DATAS_LEN = MAX_YEAR - MIN_YEAR + 1

class Solution:
    def maximumPopulation(self, logs: list[list[int]]) -> int:
        datas =[ 0 for _ in range(DATAS_LEN)]

        for l in logs:
            (b, d) = (l[0], l[1])

            datas[b - MIN_YEAR] += 1
            datas[d - MIN_YEAR] -= 1

        mx = 0
        mx_ofs = 0
        curr = 0

        for (ofs, data) in enumerate(datas):
            curr += data

            if curr > mx:
                mx = curr
                mx_ofs = ofs

        return mx_ofs + MIN_YEAR
