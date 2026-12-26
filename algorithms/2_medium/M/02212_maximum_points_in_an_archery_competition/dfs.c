#define TARGET_LEN 12

static void dfs(
    const int *restrict alice_shots,
    int *restrict bob_shots,
    const int idx,
    const int curr_score,
    const int arrows_left,
    int *restrict res, int *restrict res_score
) {
    if (idx == TARGET_LEN) {
        if (curr_score > *res_score) {
            bob_shots[TARGET_LEN - 1] += arrows_left;

            for (size_t i = 0; i < TARGET_LEN; i += 1) {
                res[i] = bob_shots[i];
                *res_score = curr_score;
            }
        }

        return;
    }

    if (arrows_left > alice_shots[idx]) {
        bob_shots[idx] = alice_shots[idx] + 1;
        dfs(alice_shots, bob_shots, idx + 1, curr_score + idx, arrows_left - alice_shots[idx] - 1, res, res_score);
        bob_shots[idx] = 0;
    }

    dfs(alice_shots, bob_shots, idx + 1, curr_score, arrows_left, res, res_score);
}
/**
 * Note: The returned array must be malloced, assume caller calls free().
 */
int *maximumBobPoints(int num_arrows, int *alice_arrows, int alice_arrows_len, int *return_len) {
    int alice_shots[TARGET_LEN];
    for (size_t i = 0; i < TARGET_LEN; i += 1) { alice_shots[i] = alice_arrows[i]; }

    int bob_shots[TARGET_LEN] = { 0 };
    int res[TARGET_LEN] = { 0 };
    int res_score = 0;

    dfs(alice_shots, bob_shots, 0, 0, num_arrows, res, &res_score);

    int *res_vec = malloc(TARGET_LEN * sizeof(*res));

    if (res_vec == NULL) {
        *return_len = -1;
        return NULL;
    }

    *return_len = TARGET_LEN;

    for (size_t i = 0; i < TARGET_LEN; i += 1) {
        res_vec[i] = res[i];
    }

    return res_vec;
}
