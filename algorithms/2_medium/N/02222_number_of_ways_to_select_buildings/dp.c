long long numberOfWays(const char *restrict s) {
    int64_t t0[3] = { 0 };
    int64_t t1[3] = { 0 };

    for (size_t i = 0; s[i] != '\0'; i += 1) {
        switch (s[i]) {
            case '0':
                t0[0] += 1;
                t0[1] += t1[0];
                t0[2] += t1[1];
                break;
            case '1':
                t1[0] += 1;
                t1[1]+= t0[0];
                t1[2] += t0[1];
                break;
            default:
                return -1;
        }
    }

    return t0[2] + t1[2];
}
