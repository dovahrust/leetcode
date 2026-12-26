int numberOfArrays(
    const int *restrict differences, const int len,
    const int lower, const int upper
) {
    const int64_t max_allowed_range = (int64_t)upper - (int64_t)lower + 1;
    int64_t min = 0;
    int64_t max = 0;
    int64_t curr = 0;

    for (int i = 0; i <len; i += 1) {
        curr += differences[i];
        min = MIN(min, curr);
        max = MAX(max, curr);

        if (max - min + 1 > max_allowed_range) { return 0; }
    }

    const int64_t range = max - min + 1;

    return (int)(max_allowed_range - range + 1);
}
