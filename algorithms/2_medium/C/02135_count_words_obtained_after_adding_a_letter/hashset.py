class Solution:
    def init_mask(self, s) -> int:
        mask = 0
        for b in s:
            shift = ord(b)- ord('a')
            mask |= (1 << shift)
        return mask
        
    def wordCount(self, start_words: list[str], target_words: list[str]) -> int:
        hs = set()
        res = 0

        for w in start_words:
            mask = self.init_mask(list(w))
            hs.add(mask)

        for w in target_words:
            wl = list(w)
            mask = self.init_mask(wl)

            for b in wl:
                shift = ord(b)- ord('a')
                flag = (1 << shift)

                if (flag ^ mask) in hs:
                    res += 1
                    break

        return res
