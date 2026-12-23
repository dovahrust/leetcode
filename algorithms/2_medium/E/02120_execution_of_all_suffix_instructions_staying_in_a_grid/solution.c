inline static int calc(
    const int n,
    int i, int j,
    const char *restrict instructions, const size_t len
) {
    int cnt = 0;

    for (size_t idx = 0; idx < len; idx += 1) {
        switch (instructions[idx]) {
            case 'R':
                j += 1;
                break;
            case 'L':
                j -= 1;
                break;
            case 'U':
                i -= 1;
                break;
            case 'D':
                i += 1;
                break;
            default:
                exit(1);
        }

        if (i >= n || j >= n || i < 0 || j < 0) {
            return cnt;
        }

        cnt += 1;
    }

    return cnt;
}

/**
 * Note: The returned array must be malloced, assume caller calls free().
 */
int *executeInstructions(
    const int n,
    const int *start_pos, const int start_pos_len,
    const char * restrict s,
    int *return_len
) {
    const size_t len = strlen(s);
    const int si = start_pos[0];
    const int sj = start_pos[1];
    
    int *restrict res = malloc(len * sizeof(*res));
    size_t res_idx = 0;

    if (res == NULL) { exit(1); }

    *return_len = (int)len;

    for (size_t i = 0; i < len; i += 1) {
        res[res_idx] = calc(n, si, sj, &s[i], len - i);
        res_idx += 1;
    }

    return res;
}
