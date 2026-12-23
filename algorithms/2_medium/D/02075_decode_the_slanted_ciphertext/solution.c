char *decodeCiphertext(const char *restrict encoded_text, const int rows_int) {
    const size_t len = strlen(encoded_text);

    if (len == 0) { return strdup(""); }

    const size_t rows = (size_t)rows_int;
    const size_t cols = len / rows;

    size_t i = 0;
    size_t j = 0;
    
    char *res = malloc((len + 1) * sizeof(*res));

    if (res == NULL) { exit(1); }

    size_t res_idx = 0;

    while (true) {
        res[res_idx] = encoded_text[i * cols + j];
        res_idx += 1;

        if (i == 0 && j == cols - 1) { break; }

        i += 1;
        j += 1;

        if (i == rows || j == cols) {
            j = j - i + 1;
            i = 0;
        }
    }

    while (res_idx > 0 && res[res_idx - 1] == ' '){
        res_idx -= 1;
    }

    res[res_idx] = '\0';
    return res;
}
