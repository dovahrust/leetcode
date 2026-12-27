class Solution:
    def canFormArray(self, arr: list[int], pieces: list[list[int]]) -> bool:
        hm = {}
        for p in pieces:
            hm[p[0]] = p

        a_len = len(arr)
        i = 0

        while i < a_len:
            p = hm.get(arr[i])
            
            if p == None:
                return False

            p_len = len(p)

            if p != arr[i : (i + p_len)]:
                return False

            i += p_len

        return True
