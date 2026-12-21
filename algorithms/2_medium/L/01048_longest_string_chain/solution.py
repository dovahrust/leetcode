class Solution:
    def is_wa_predecessor_of_wb(self, wa, wb) -> bool:
        wa_len = len(wa)
        wb_len = len(wb)

        if wb_len != wa_len + 1:
            return False

        skip_used = False
        i = 0
        j = 0

        while i < wa_len and j < wb_len:
            if wa[i] != wb[j]:
                if skip_used:
                    return False;

                skip_used = True
                j += 1
            else:
                i += 1
                j += 1

        return True
    
    def longestStrChain(self, words: list[str]) -> int:
        words.sort(key = lambda x: len(x))

        n = len(words)
        longest = [1 for _ in range(n)]

        for i in range(n):
            for j in range(i + 1, n):
                if self.is_wa_predecessor_of_wb(words[i], words[j]):
                    longest[j] = max(longest[j], longest[i] + 1)

        return max(longest)
