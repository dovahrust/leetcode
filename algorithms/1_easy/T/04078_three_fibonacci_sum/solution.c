bool threeFibonacciSum(const int n) {
    if ((n & 1) != 0) { return false; }

    int a = 0;
    int b = 1;

    while ((a + b) * 2 < n) {
        const int c = a + b;
        a = b;
        b = c;
    }

    return (a + b) * 2 == n;
}
