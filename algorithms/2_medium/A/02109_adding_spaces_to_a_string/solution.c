char *addSpaces(
    const char *restrict s,
    const int *restrict spaces, const int spaces_len
) {
    if (spaces_len == 0) {
        char *dup = strdup(s);
        if (dup == NULL) {
            exit(1);
        }
        return dup;
    }

    const size_t s_len = strlen(s);
    const size_t res_cap = 1 + s_len + (size_t)spaces_len;
    char *restrict res = malloc(res_cap * sizeof(*res));

    if (res == NULL) { exit(1); }

    res[res_cap - 1] = '\0';

    size_t idx_push_space = (size_t)spaces[0];
    int spaces_idx = 1;
    size_t res_idx = 0;


    for (size_t i = 0; i < s_len; i += 1) {
        if (i == idx_push_space) {
            res[res_idx] = ' ';
            res_idx += 1;

            if (spaces_idx < spaces_len) {
                idx_push_space = (size_t)spaces[spaces_idx];
                spaces_idx += 1;
            } else {
                for (size_t j = i; j < s_len; j += 1) {
                    res[res_idx] = s[j];
                    res_idx += 1;
                }
                break;
            }
        }

        res[res_idx] = s[i];
        res_idx += 1;
    }

    return res;
}
