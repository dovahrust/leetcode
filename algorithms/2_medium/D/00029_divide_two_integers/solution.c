int divide(const int dividend, const int divisor) {
    const bool is_neg = (dividend < 0) != (divisor < 0);
    int64_t dd = ABS((int64_t)dividend);
    int64_t dv = ABS((int64_t)divisor);

    if (dv > dd) { return 0; }

    int64_t base = 1;

    while ((dv << 1) <= dd) {
        dv <<= 1;
        base <<= 1;
    }

    int64_t res = 0;
    while (dd >= dv && dv != 0) {
        res += base;
        dd -= dv;
        while (dv > dd && dv != 0) {
            dv >>= 1;
            base >>= 1;
        }
    }

    if (is_neg) { res = -res; }

    if (res < (int64_t)INT_MIN) { return INT_MIN; }

    if (res > (int64_t)INT_MAX) { return INT_MAX; }

    return res;
}
