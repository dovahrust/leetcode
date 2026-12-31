#define MAX_VAL 50
#define MIN_VAL 1

bool isCovered(int **ranges, int ranges_len, int *ranges_cols_data, int l, int r) {
    int arr[MAX_VAL + 2] = { 0 };

    assert(l >= MIN_VAL && l <= r && r <= MAX_VAL);

    for (size_t idx = 0; idx < ranges_len; idx += 1) {
        const int lo = ranges[idx][0];
        const int hi = ranges[idx][1];

        assert(lo >= MIN_VAL && lo <= hi && hi <= MAX_VAL);

        arr[lo] += 1;
        arr[hi + 1] -= 1;
    }

    for (int i = MIN_VAL; i <= MAX_VAL; i += 1) {
        arr[i] += arr[i - 1];
    }

    for (int i = l; i <= r; i += 1) {
        if (arr[i] == 0) {
            return false;
        }
    }

    return true;
}
