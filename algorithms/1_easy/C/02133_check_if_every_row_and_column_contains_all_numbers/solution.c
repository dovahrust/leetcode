#define FLAG_ROW 1
#define FLAG_COL 2

bool checkValid(int **matrix, const int n, int *matrix_cols_data) {
    uint8_t *restrict seen = malloc(((size_t)n + 1) * sizeof(*seen));

    if (seen == NULL) { exit(1); }

    for (int i = 0; i < n; i += 1) {
        for (int j = 0; j < n; j += 1) { seen[j + 1] = 0; }

        for (int j = 0; j < n; j += 1) {
            const int v1 = matrix[i][j];
            const int v2 = matrix[j][i];

            if (v1 <= 0 || v1 > n || v2 <= 0 || v2 > n) { return false; }

            if ((seen[v1] & FLAG_ROW) != 0 || (seen[v2] & FLAG_COL) != 0) {
                return false;
            }

            seen[v1] |= FLAG_ROW;
            seen[v2] |= FLAG_COL;
        }
    }

    free(seen);
    return true;
}
