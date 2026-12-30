class Solution:
    def kthDistinct(self, arr: list[str], k: int) -> str:
        hm = defaultdict(int)
        for a in arr:
            hm[a] += 1

        for a in arr:
            if hm[a] == 1:
                if k == 1:
                    return a
                k -= 1

        return ""
