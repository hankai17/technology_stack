import torch
from torch import nn
from d2l import torch as d2l
import matplotlib.pyplot as plt

n_train = 50  # 训练样本数
x_train, _ = torch.sort(torch.rand(n_train) * 5)    # 排序后的训练样本
                                                    # 生成 50 个服从 [ 0 , 1) [0,1) 均匀分布的随机数，形状 (50,)
                                                    # 把范围从 [ 0 , 1) [0,1) 线性拉伸到 [ 0 , 5) [0,5)。这样训练输入的覆盖区间是 0 到 5，和后面测试集

def f(x):
    return 2 * torch.sin(x) + x**0.8

y_train = f(x_train) + torch.normal(0.0, 0.5, (n_train,))  # 训练样本的输出
x_test = torch.arange(0, 5, 0.1)  # 测试样本 0.0, 0.1, 0.2, …, 4.9
y_truth = f(x_test)  # 测试样本的真实输出
n_test = len(x_test)  # 测试样本数
n_test

def plot_kernel_reg(y_hat):
    d2l.plot(x_test, [y_truth, y_hat], 'x', 'y', legend=['Truth', 'Pred'],
             xlim=[0, 5], ylim=[-1, 5])
    d2l.plt.plot(x_train, y_train, 'o', alpha=0.5);

y_hat = torch.repeat_interleave(y_train.mean(), n_test)
plot_kernel_reg(y_hat)
#plt.show()



# X_repeat的形状:(n_test,n_train), # 每一行都包含着相同的测试输入（例如：同样的查询）
X_repeat = x_test.repeat_interleave(n_train).reshape((-1, n_train))     # [50][50] 每行元素均一样
# x_train包含着键。attention_weights的形状：(n_test,n_train),
# 每一行都包含着要在给定的每个查询的值（y_train）之间分配的注意力权重
attention_weights = nn.functional.softmax(-(X_repeat - x_train)**2 / 2, dim=1)  # 高斯核归一化
                                                                                # [50][50]每行内部元素均一样 - [50广播][50] 即50行一样的服从[0,1][0,1)分布的随机数
                                                                                # attention_weights 是 50×50 矩阵：行 = 50 个固定测试点位（查询），列 = 50 个随机训练点（键），元素 = 固定点位分给训练点的权重，每行和为 1。y_hat = attention_weights @ y_train 用每行的权重对 y_train（训练输出）加权求和，得到该固定点位的预测。
# y_hat的每个元素都是值的加权平均值，其中的权重是注意力权重
y_hat = torch.matmul(attention_weights, y_train)
plot_kernel_reg(y_hat)

d2l.show_heatmaps(attention_weights.unsqueeze(0).unsqueeze(0),  # 每个测试点只把注意力集中在数值接近它的训练点上，权重随距离衰减，且随查询位置动态移动
                  xlabel='Sorted training inputs', ylabel='Sorted testing inputs')
#plt.show()

class NWKernelRegression(nn.Module):							# 带可学习参数的 NW 核回归
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.w = nn.Parameter(torch.rand((1,), requires_grad=True))

    def forward(self, queries, keys, values):
        # queries和attention_weights的形状为(查询个数，“键－值”对个数)
        queries = queries.repeat_interleave(keys.shape[1]).reshape((-1, keys.shape[1]))
        self.attention_weights = nn.functional.softmax(
            -((queries - keys) * self.w)**2 / 2, dim=1)
        # values的形状为(查询个数，“键－值”对个数)
        return torch.bmm(self.attention_weights.unsqueeze(1),
                         values.unsqueeze(-1)).reshape(-1)

X_tile = x_train.repeat((n_train, 1)) 	# X_tile的形状:(n_train，n_train)，每一行都包含着相同的训练输入	每一行都是同一个 x_train 向量，50 行完全相同。
Y_tile = y_train.repeat((n_train, 1)) 	# Y_tile的形状:(n_train，n_train)，每一行都包含着相同的训练输出
keys = X_tile[(1 - torch.eye(n_train)).type(torch.bool)].reshape((n_train, -1)) 	# keys的形状:('n_train'，'n_train'-1)
values = Y_tile[(1 - torch.eye(n_train)).type(torch.bool)].reshape((n_train, -1)) 	# values的形状:('n_train'，'n_train'-1)

net = NWKernelRegression()
loss = nn.MSELoss(reduction='none')
trainer = torch.optim.SGD(net.parameters(), lr=0.5)
animator = d2l.Animator(xlabel='epoch', ylabel='loss', xlim=[1, 5])

for epoch in range(5):
    trainer.zero_grad()
    l = loss(net(x_train, keys, values), y_train)
    l.sum().backward()
    trainer.step()
    print(f'epoch {epoch + 1}, loss {float(l.sum()):.6f}')
    animator.add(epoch + 1, float(l.sum()))

keys = x_train.repeat((n_test, 1)) 		# keys的形状:(n_test，n_train)，每一行包含着相同的训练输入（例如，相同的键）
values = y_train.repeat((n_test, 1)) 	# value的形状:(n_test，n_train)
y_hat = net(x_test, keys, values).unsqueeze(1).detach()
plot_kernel_reg(y_hat)
plt.show()
