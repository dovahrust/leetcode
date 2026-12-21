class Solution:
    def dfs(self, curr, stones, idx, seen, cols) -> bool:
        if idx == len(stones):
            return abs(curr)

        if seen[idx * cols + abs(curr)]:
            return sys.maxsize

        seen[idx * cols + abs(curr)] = True

        return min(
            self.dfs(curr + stones[idx], stones, idx + 1, seen, cols),
            self.dfs(curr - stones[idx], stones, idx + 1, seen, cols)
        )

    def lastStoneWeightII(self, stones: list[int]) -> int:
        sum_stones = sum(stones)

        rows = len(stones)
        cols = sum_stones + 1
        seen = [False for _ in range(rows * cols)]

        return self.dfs(0, stones, 0, seen, cols)
