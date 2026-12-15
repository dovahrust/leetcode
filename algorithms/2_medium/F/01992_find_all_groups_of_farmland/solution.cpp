class Solution {
public:
    static vector<vector<int>> findFarmland(const vector<vector<int>>& land) {
        const size_t rows = land.size();
        const size_t cols = land[0].size();
        auto res = vector<vector<int>>();
        auto parents = vector<pair<int, int>>(rows * cols, {-1, -1});

        for (size_t i = 0; i < rows; i += 1) {
            for (size_t j = 0; j < cols; j += 1) {
                if (land[i][j] == 1) {
                    if (i > 0 && land[i - 1][j] == 1) {
                        parents[i * cols + j] = parents[(i - 1) * cols + j];
                    } else if (j > 0 && land[i][j - 1] == 1) {
                        parents[i * cols + j] = parents[i * cols + j - 1];
                    } else {
                        parents[i * cols + j] = { static_cast<int>(i), static_cast<int>(j) };
                    }

                    if (
                        (i +  1 == rows || land[i + 1][j] == 0) &&
                        (j +  1 == cols || land[i][j + 1] == 0)
                     ) {
                        auto [pi, pj] = parents[i * cols + j];
                        res.emplace_back(vector<int>{
                            pi,
                            pj,
                            static_cast<int>(i), 
                            static_cast<int>(j)
                        });
                    }
                }
            }
        }

        return res;
    }
};
