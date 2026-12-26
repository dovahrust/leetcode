long long mostPoints(int **questions, const int len, const int *questions_cols_data) {
    int64_t *restrict dp = malloc(((size_t)len + 1) * sizeof(*dp));

    if (dp == NULL) { return -1; }

    dp[len] = 0;

    for (int i = len - 1; i >= 0; i -= 1) {
        const int64_t point = questions[i][0];
        const int brain_power = questions[i][1];
        const int64_t skip = dp[i + 1];
        const int64_t keep = point + (i + brain_power + 1 < len ? dp[i + brain_power + 1] : 0);
        dp[i] = MAX(keep, skip);
    }

    const int64_t res = dp[0];
    free(dp);
    return res;
}
