class Solution:
    def mostPoints(self, questions: list[list[int]]) -> int:
        n = len(questions)
        dp = [0 for _ in range(n + 1)]

        for i in range(n - 1, -1, -1):
            (point, brain_power) = (questions[i][0], questions[i][1])
            skip = dp[i + 1]
            keep = point + (dp[i + brain_power + 1] if i + brain_power + 1 < n else 0)
            dp[i] = max(keep, skip)

        return dp[0]
