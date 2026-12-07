inline static bool is_prime(const int v) {
    if (v <= 1) { return false; }

    const int sqrt_v = (int)sqrt((double)v);

    for (int i = 2; i <= sqrt_v; i += 1) {
        if (v % i == 0) { return false; }
    }

    return true;
}

bool isThree(int n) {
    if (n <= 1) { return false; }

    const int sqrt_n = (int)sqrt((double)n);

    if (sqrt_n * sqrt_n != n) { return false; }

    return is_prime(sqrt_n);
}
