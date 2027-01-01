static bool dfs(
    int *restrict res, const int res_len,
    int idx,
    const int n, 
    bool *restrict seen
) {
    while (idx < res_len && res[idx] != -1) { idx += 1; }

    if (idx == res_len) { return true; }

    for (int i = n; i >= 1; i -=1) {
        if (seen[i]) { continue; }

        if (i != 1 && idx + i >= res_len) { return false; }

        if (i != 1 && res[idx + i] != -1) { continue; }

        res[idx] = i;

        if (i != 1) { res[idx + i] = i; }

        seen[i] = true;

        if (dfs(res, res_len, idx + 1, n, seen)) {
            return true;
        }

        seen[i] = false;

        res[idx] = -1;

        if (i != 1) { res[idx + i] = -1; }
    }

    return false;
}

/**
 * Note: The returned array must be malloced, assume caller calls free().
 */
int* constructDistancedSequence(int n, int *return_len) {
    const int res_len = (2 * n) - 1;
    int *restrict res = malloc((size_t)res_len * sizeof(*res));
    if (res == NULL) { goto err; }

    bool *restrict seen = calloc((size_t)(n + 1), sizeof(*seen));
    if (seen == NULL) { goto err_free_res; }

    for (int i = 0; i < res_len; i += 1) { res[i] = -1; }

    if (!dfs(res, res_len, 0, n, seen)) { goto err_free_seen_res; }

    free(seen);
    *return_len = res_len;
    return res;

err_free_seen_res:
    free(seen);
err_free_res:
    free(res);
err:
    *return_len = -1;
    return NULL;
}
