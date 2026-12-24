from enum import Enum

class State(Enum):
    Once = 1
    Multi = 2

class Solution:
    def findLonely(self, nums: list[int]) -> list[int]:
        res = []
        hm = {}
        for num in nums:
            if num in hm:
                hm[num] = State.Multi
            else:
                hm[num] = State.Once

        for num in nums:
            if (
                hm[num] == State.Once and
                (num - 1) not in hm and
                (num + 1) not in hm
            ):
                res.append(num)

        return res
