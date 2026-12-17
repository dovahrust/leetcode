class Solution:
    def threeFibonacciSum(self, n: int) -> bool:
        if (n & 1) != 0:
            return False

        a = 0
        b = 1

        while (a + b) * 2 < n:
            (a, b) = (b, a + b)

        return (a + b) * 2 == n
