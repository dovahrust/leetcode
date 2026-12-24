class Solution:
    def checkValid(self, matrix: list[list[int]]) -> bool:
        n = len(matrix)

        for i in range(n):
            seen_col = [False for _ in range(n + 1)]
            seen_row = [False for _ in range(n + 1)]

            for j in range(n):
                v1 = matrix[i][j]
                v2 = matrix[j][i]

                if v1 <= 0 or v1 > n or v2 <= 0 or v2 > n:
                    return False

                if seen_row[v1] or seen_col[v2]:
                    return False

                seen_row[v1] = True
                seen_col[v2] = True

        return True
