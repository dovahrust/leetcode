class Solution:
    def assignUmbrella(self, rain: list[int]) -> list[str]:
        if len(rain) == 0:
            return []

        n = len(rain)
        res = []
        a = 0
        b = 0

        for i in range(n):
            if rain[i] == 0:
                res.append("None")
            elif i + 1 == n or rain[i + 1] == 0 or b < a:
                res.append("Bob")
                b += 1
            else:
                res.append("Alice")
                a += 1
        
        return res
        
