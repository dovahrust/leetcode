class Solution:
    def findFarmland(self, land: List[List[int]]) -> List[List[int]]:
        rows = len(land)
        cols = len(land[0])
        parents = [(-1, -1) for _ in range(rows * cols)]
        res = []

        for i in range(rows):
            for j in range(cols):
                if land[i][j] == 1:
                    if i > 0 and land[i - 1][j] == 1:
                        parents[i * cols + j] = parents[(i - 1) * cols + j]
                    elif j > 0 and land[i][j - 1] == 1:
                        parents[i * cols + j] = parents[i * cols + j - 1]
                    else:
                        parents[i * cols + j] = (i, j)

                    if (
                        (i +  1 == rows or land[i + 1][j] == 0) and
                        (j +  1 == cols or land[i][j + 1] == 0)
                    ):
                        (pi, pj) = parents[i * cols + j]
                        res.append([pi, pj, i, j])

        return res
