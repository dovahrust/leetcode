class Solution:
    def addSpaces(self, s: str, spaces: list[int]) -> str:
        if len(spaces) == 0:
            return s

        parts = []
        prev = 0
        chars = list(s)

        for space in spaces:
            parts.append(''.join(chars[prev : space]))
            prev = space

        parts.append(''.join(chars[prev : ]))

        return ' '.join(parts)
