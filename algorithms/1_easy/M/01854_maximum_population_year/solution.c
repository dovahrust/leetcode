#define MIN_YEAR 1950
#define MAX_YEAR 2050
#define DATAS_LEN (MAX_YEAR - MIN_YEAR + 1)

int maximumPopulation(int **logs, int logs_len, int *logs_cols_data) {
    int datas[DATAS_LEN] = { 0 };

    for (int i = 0; i < logs_len; i += 1) {
        const int b = logs[i][0];
        const int d = logs[i][1];
        datas[b - MIN_YEAR] += 1;
        datas[d - MIN_YEAR] -= 1;
    }

    int max = 0;
    int max_ofs = 0;
    int curr = 0;

    for (int i = 0; i < DATAS_LEN; i += 1) {
        curr += datas[i];

        if (curr > max) {
            max = curr;
            max_ofs = i;
        }
    }

    return max_ofs + MIN_YEAR;
}
