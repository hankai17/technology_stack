import torch
from torch import nn
from d2l import torch as d2l
import matplotlib.pyplot as plt

#@save
def masked_softmax(X, valid_lens):
    """通过在最后一个轴上掩蔽元素来执行softmax操作"""
    # X:3D张量，valid_lens:1D或2D张量
    if valid_lens is None:                              # 快速路径：不需要掩蔽 说明没有变长问题，所有位置都有效，直接对最后一维做普通 softmax 即可。
        return nn.functional.softmax(X, dim=-1)
    else:
        shape = X.shape
        if valid_lens.dim() == 1:
            valid_lens = torch.repeat_interleave(valid_lens, shape[1])  # shape[1] 是 n_queries（每个样本有多少个查询）
                                                                        # repeat_interleave([3,2], 4) → [3,3,3,3, 2,2,2,2]
        else:
            valid_lens = valid_lens.reshape(-1)
                                                                        # valid_lens = [[3, 2, 1], [4, 4, 3]]
                                                                        #   reshape(-1) → [3, 2, 1, 4, 4, 3]
        # 最后一轴上被掩蔽的元素使用一个非常大的负值替换，从而其softmax输出为0
        X = d2l.sequence_mask(X.reshape(-1, shape[-1]), valid_lens,     # X.reshape(-1, shape[-1]) 把 (batch, n_queries, n_keys) 展平成 (batch × n_queries, n_keys)
                                                                        #   (batch=2, n_queries=3, n_keys=4)  →  (6, 4)
                                                                        # sequence_mask 的语义是：对每一行，保留前 valid_len 个元素，后面的全部替换为 value
                                                                        #   [1.0, 2.0, 3.0, 4.0]，valid_len = 2：sequence_mask → [1.0, 2.0, -1e6, -1e6]
                              value=-1e6)
        return nn.functional.softmax(X.reshape(shape), dim=-1)

print(masked_softmax(torch.rand(2, 2, 4), torch.tensor([2, 3])))

#AdditiveAttention 用三个 nn.Linear 实现 Wq , Wk, Wv
#forward 先把 Q/K 投影到同一隐藏维，用 unsqueeze(2) 和 unsqueeze(1) 广播相加得到所有“查询–键”对的融合向量 (batch, n_queries, n_keys, h)，
#过 tanh 后用 w_v 压成标量分数 (batch, n_queries, n_keys)，masked_softmax 归一化并屏蔽 padding，
#最后 bmm 对 values 加权求和，输出 (batch, n_queries, d_v)。它和核回归骨架完全一样，只是 Q/K/V 变成向量、打分函数变成可学习的加性网络。

#@save
class AdditiveAttention(nn.Module):     #加性注意力
    def __init__(self, key_size, query_size, num_hiddens, dropout, **kwargs):
        super(AdditiveAttention, self).__init__(**kwargs)
        self.W_k = nn.Linear(key_size, num_hiddens, bias=False)
        self.W_q = nn.Linear(query_size, num_hiddens, bias=False)
        self.w_v = nn.Linear(num_hiddens, 1, bias=False)
        self.dropout = nn.Dropout(dropout)

    def forward(self, queries, keys, values, valid_lens):
        queries, keys = self.W_q(queries), self.W_k(keys)
        # 在维度扩展后，
        # queries的形状：(batch_size，查询的个数，1，num_hidden)
        # key的形状：(batch_size，1，“键－值”对的个数，num_hiddens)
        # 使用广播方式进行求和
        features = queries.unsqueeze(2) + keys.unsqueeze(1)
        features = torch.tanh(features)
        # self.w_v仅有一个输出，因此从形状中移除最后那个维度。
        # scores的形状：(batch_size，查询的个数，“键-值”对的个数)
        scores = self.w_v(features).squeeze(-1)
        self.attention_weights = masked_softmax(scores, valid_lens)
        # values的形状：(batch_size，“键－值”对的个数，值的维度)
        return torch.bmm(self.dropout(self.attention_weights), values)

queries, keys = torch.normal(0, 1, (2, 1, 20)), torch.ones((2, 10, 2)) # values的小批量，两个值矩阵是相同的
values = torch.arange(40, dtype=torch.float32).reshape(1, 10, 4).repeat(2, 1, 1)
valid_lens = torch.tensor([2, 6])

attention = AdditiveAttention(key_size=2, query_size=20, num_hiddens=8,
                              dropout=0.1)
attention.eval()
print(attention(queries, keys, values, valid_lens))

#plt.show()

#问题 1：即使 Q/K 同构、不投影，加性注意力也不等于高斯核打分——高斯核只看差值（平移不变、对称、单峰），加性注意力看融合表示（可不对称、可多峰），只能通过
#   退化成“学出来的核”，但不自动是高斯核。
#问题 2：抛开形状，打分机制的本质区别是三种相似性范式——距离型（核，看数值接近）、方向型（点积，看方向对齐）、学习型（加性，让网络自己学相似度）。
#三者表达力递增、计算代价递增、几何假设依次放宽；高斯核和点积在 softmax 归一化、键模长相近时可以互相近似，但对模长的处理相反（一个惩罚、一个奖励），这是缩放因子存在的根本原因。
