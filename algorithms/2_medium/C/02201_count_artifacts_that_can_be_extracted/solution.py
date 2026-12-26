class Solution:
    def digArtifacts(self, n: int, artifacts: list[list[int]], dig: list[list[int]]) -> int:
        assert(n >= 1 and n <= 1000)
        grid = [False for _ in range(n * n)]

        for d in dig:
            (i, j) = (d[0], d[1])
            grid[i * n + j] = True

        cnt = 0

        for a in artifacts:
            (i1, j1, i2, j2) = (a[0], a[1], a[2], a[3])

            is_valid = True

            for i in range(i1, i2 + 1):
                for j in range(j1, j2 + 1):
                    if not grid[i * n + j]:
                        is_valid = False
                        break
                if not is_valid:
                    break

            if is_valid:
                cnt += 1

        return cnt
