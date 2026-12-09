static size_t find_parent(size_t *restrict parents, size_t u) {
    while (u != parents[u]) {
        parents[u] = parents[parents[u]];
        u = parents[u];
    }
    return u;
}

bool equationsPossible(char** equations, const int len) {
    size_t parents[256] = { 0 };

    for (size_t i = 0; i < 256; i += 1) { parents[i] = i; }

    for (int i = 0; i < len; i += 1) {
        if (equations[i][1] == '=') {
            const size_t u = equations[i][0];
            const size_t v = equations[i][3];
            const size_t pu = find_parent(parents, u);
            const size_t pv = find_parent(parents, v);
            parents[pu] = pv;
        }
    }

    for (int i = 0; i < len; i += 1) {
        if (equations[i][1] == '!') {
            const size_t u = equations[i][0];
            const size_t v = equations[i][3];
            const size_t pu = find_parent(parents, u);
            const size_t pv = find_parent(parents, v);
            
            if (pu == pv) { return false; }
        }
    }

    return true;
}
