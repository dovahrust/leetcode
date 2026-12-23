class Solution:
    def executeInstructions(self, n: int, start_pos: list[int], s: str) -> list[int]:
        l  = list(s)
        len_l = len(l)
        (si, sj) = (start_pos[0], start_pos[1])
        res = []

        for x in range(len_l):
            cnt = 0
            i = si
            j = sj

            for y in range(x, len_l):
                match l[y]:
                    case 'R': j += 1
                    case 'L': j -= 1
                    case 'U': i -= 1
                    case 'D': i += 1

                if i >= n or j >= n or i < 0 or j < 0:
                    break

                cnt += 1

            res.append(cnt)

        return res
