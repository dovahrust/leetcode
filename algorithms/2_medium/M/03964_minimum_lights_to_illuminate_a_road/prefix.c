int minLights(const int *restrict lights, const int lights_len) {
    assert(lights != NULL && lights_len >= 0);
    int *restrict prefix = calloc((size_t)(lights_len + 3), sizeof(*prefix));
    assert(prefix != NULL);

    for (int i = 0; i < lights_len; i += 1) {
        const int light = lights[i];
        if (light > 0) {
            const int lo = MAX(i - light, 0);
            const int hi = MIN(i + light + 1, lights_len);
            prefix[lo] += 1;
            prefix[hi] -= 1;
        }
    }

    int sum = 0;
    int cnt_need = 0;
    for (int i = 0; i < lights_len; i += 1) {
        sum += prefix[i];
        if (sum == 0) {
            sum += 1;
            cnt_need += 1;
            prefix[i + 3] -= 1;
        }
    }

/* cleanup: */
    free(prefix);
    return cnt_need;
}
