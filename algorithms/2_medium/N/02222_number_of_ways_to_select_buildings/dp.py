class Solution:
    def numberOfWays(self, s: str) -> int:
        t0 = [0, 0, 0]
        t1 = [0, 0, 0]

        for b in s:
            match b:
                case '0':
                    t0[0] += 1
                    t0[1] += t1[0]
                    t0[2] += t1[1]
                case '1':
                    t1[0] += 1
                    t1[1]+= t0[0]
                    t1[2] += t0[1]

        return t0[2] + t1[2];
