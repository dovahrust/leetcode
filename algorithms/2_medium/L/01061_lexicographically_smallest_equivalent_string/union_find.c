static uint8_t find_parents(uint8_t *restrict parents, uint8_t u) {
    while (u != parents[u]) {
        parents[u] = parents[parents[u]];
        u = parents[u];
    }
    return u;
}

char* smallestEquivalentString(char *s1, char *s2, char *base_str) {
    uint8_t parents[256] = { 0 };

    for (size_t i = 0; i < 256; i += 1) { parents[i] = (uint8_t)i; }

    const size_t n = strlen(s1);

    for (size_t i = 0; i < n; i += 1) {
        const uint8_t pc1 = find_parents(parents, s1[i]);
        const uint8_t pc2 = find_parents(parents, s2[i]);

        if (pc1 == pc2) { continue; }

        const uint8_t small = pc1 > pc2 ? pc2 : pc1;
        const uint8_t big = pc1 > pc2 ? pc1 : pc2;

        parents[big] = small;
    }

    for (size_t i = 0; base_str[i] != '\0'; i += 1) {
        base_str[i] = find_parents(parents, base_str[i]);
    }

    return base_str;
}
