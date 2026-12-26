TARGET_LEN = 12

    
class Solution:
    def dfs(
        self,
        alice_shots,
        bob_shots,
        idx,
        curr_score,
        arrows_left,
        res
    ):
        if idx == TARGET_LEN:
            if curr_score > self.res_score:
                bob_shots[TARGET_LEN - 1] += arrows_left

                for i in range(TARGET_LEN):
                    res[i] = bob_shots[i]
                    self.res_score = curr_score

            return

        if arrows_left > alice_shots[idx]:
            bob_shots[idx] = alice_shots[idx] + 1
            self.dfs(alice_shots, bob_shots, idx + 1, curr_score + idx, arrows_left - alice_shots[idx] - 1, res)
            bob_shots[idx] = 0

        self.dfs(alice_shots, bob_shots, idx + 1, curr_score, arrows_left, res)

    def maximumBobPoints(self, num_arrows: int, alice_shots: list[int]) -> list[int]:
        bob_shots = [0 for _ in range(TARGET_LEN)]
        res = [0 for _ in range(TARGET_LEN)]
        self.res_score = 0

        self.dfs(alice_shots, bob_shots, 0, 0, num_arrows, res)

        return res
