int minimumRefill(
    const int *restrict plants, const int len,
    const int capacity_a,
    const int capacity_b
) {
    int lo = 0;
    int hi = len - 1;
    int cnt = 0;
    int a = capacity_a;
    int b = capacity_b; 

    while (lo < hi) {
        if (a < plants[lo]) {
            cnt += 1;
            a = capacity_a;
        }
        a -= plants[lo];

        if (b < plants[hi]) {
            cnt += 1;
            b = capacity_b;
        }
        b -= plants[hi];

        lo += 1;
        hi -= 1;
    }

    if (lo == hi) {
        const int mx = MAX(a, b);

        if (plants[lo] > mx) {
            cnt += 1;
        }
    }

    return cnt;
}
