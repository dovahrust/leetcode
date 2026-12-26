#define MAX_ALLOWED_INPUT 100

/**
 * Note: The returned array must be malloced, assume caller calls free().
 */
int* toggleLightBulbs(const int *restrict bulbs, const int len, int *return_len) {
    bool states[MAX_ALLOWED_INPUT + 1] = { 0 };

    for (int i = 0; i < len; i += 1) {
        states[bulbs[i]] = !states[bulbs[i]];
    }

    int res_len = 0;
    for (int i = 0; i <= MAX_ALLOWED_INPUT; i += 1) {
        if (states[i]) {
            res_len += 1;
        }
    }

    if (res_len == 0) {
        *return_len = 0;
        return NULL;
    }

    int *restrict res = malloc((size_t)res_len * sizeof(*res));
    if (res == NULL) {
        *return_len = -1;
        return NULL;
    }
    *return_len = res_len;
    int res_idx = 0;
    
    for (int i = 0; i <= MAX_ALLOWED_INPUT; i += 1) {
        if (states[i]) {
            res[res_idx] = i;
            res_idx += 1;
        }
    }

    return res;
}
