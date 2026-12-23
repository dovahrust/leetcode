class Solution:
    def decodeCiphertext(self, encoded_text: str, rows: int) -> str:
        if len(encoded_text) == 0:
            return ""

        chars = list(encoded_text)
        cols = len(chars) // rows

        i = 0
        j = 0
        res = []

        while True:
            res.append(chars[i * cols + j])

            if i == 0 and j == cols - 1:
                break;

            i += 1
            j += 1

            if i == rows or j == cols:
                j = j - i + 1
                i = 0

        while res and res[-1] == ' ':
            res.pop()

        return ''.join(res)
