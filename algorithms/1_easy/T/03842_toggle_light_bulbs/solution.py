class Solution:
    def toggleLightBulbs(self, bulbs: list[int]) -> list[int]:
        MAX_INPUT_SIZE = 100
        states = [False] * (MAX_INPUT_SIZE + 1)

        for bulb in bulbs:
            states[bulb] = not states[bulb]

        res = []

        for i in range(MAX_INPUT_SIZE + 1):
            if states[i]:
                res.append(i)
        
        return res
