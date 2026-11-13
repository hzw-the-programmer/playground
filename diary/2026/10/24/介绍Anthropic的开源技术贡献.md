> 先说明一点：**Anthropic 没有开源 Claude 权重模型**，它的开源贡献集中在**协议标准、对齐评测、可解释性工具、开发者 SDK、Agent 生态、研究代码**，这是它和 Llama、Mistral 路线最大区别。

## 一、Model Context Protocol（MCP）｜最核心开源标准

**模型上下文协议 MCP**，是 Anthropic 发起、开源、后捐赠给 Linux 基金会下 AAIF（Agentic AI Foundation）的开放协议。

- 定位：AI 智能体 / 大模型统一对接外部数据源、工具、本地系统的标准；替代零散的自定义集成，让任何模型可以标准化连接文件、数据库、Git、SaaS、开发环境
- 产出物：协议规范、多语言官方 SDK、MCP Server 开源仓库、MCP Registry
- 生态：Claude Desktop 原生支持，Cursor、GitHub Copilot、各类云厂商接入；Python+TS SDK 月下载量很高
- 治理：由社区中立基金会托管，厂商中立

## 二、Agent Skills 开放标准

同样捐赠给 AAIF，和 MCP 配套的 Agent 技能标准

- 用 `SKILL.md` 规范描述一个 Agent 任务、工作流、知识，让技能跨平台互通
- 覆盖 VS Code、Cursor、Copilot 等 70+ 平台，大量社区技能包
- 构建可分发、可移植的智能体能力单元

## 三、对齐与安全评测工具（Alignment Eval）

### 1. Petri

开源对齐测试工具箱，**不限于 Claude，可测任意大模型**

- 机制： auditor 模型模拟多轮对话诱导，judge 模型打分，检测欺骗、谄媚、服从有害指令等风险行为
- 被英国 AISI 等安全机构用于模型安全评估；Claude Sonnet 4.5+ 内部评估依赖它

### 2. Bloom

和 Petri 互补的开源自动行为评估框架

- 输入一种风险行为，自动批量生成评测场景，量化该行为出现频率；解决评测集容易被污染、手工标注成本高的问题

## 四、模型可解释性：Circuit Tracing 电路追踪工具

开源归因图生成库 + Neuronpedia 交互式前端

- 用于追踪 LLM 内部激活通路，可视化模型推理电路、归因决策来源
- 支持 Llama、Gemma 等开源权重模型；研究者可以修改特征、观察输出变化，研究多步推理、跨语言表征等内部机制

## 五、开发者工具与 SDK

1. **官方 Python / TypeScript SDK**（anthropic-sdk-python、anthropic-sdk-typescript）：Apache 开源，完整支持 Claude API、流式输出、工具调用、Prompt Cache、文件 API、批量推理等能力
2. **Claude Code**：终端内开源 Agent 编码工具，读取本地代码库、执行命令、Git 工作流，自然语言编程助手，社区热度很高
3. **Anthropic Cookbook**：大量可直接复制的 Notebook 示例：RAG、多模态、子智能体、工具调用、数据分析等最佳实践
4. **Anthropic Quickstarts**：可部署样板项目：客服 Agent、数据分析 Agent、Computer Use 计算机操作 Demo 等
5. Claude Plugins 官方插件仓库，配套 Claude Code

## 六、研究开源 & 开放论文

Anthropic 大量对齐、可解释性、RLHF / Constitutional AI（宪法 AI）研究以论文、配套代码、数据集开放：

- **Constitutional AI（宪法 AI）**：核心对齐范式本身是公开研究成果，启发整个行业基于原则反馈做对齐，虽然训练代码不公开，但方法、实验、评估方案公开
- 发布大量可复现的 interpretability、scaling laws、AI safety 实验代码与评测脚本

## 七、总结一句话概括贡献路线

Anthropic 的开源策略：**不开源基座权重，但开源 Agent 互联基础设施 + 安全评测栈 + 开发者工具链，推动行业形成中立互通的智能体生态**，MCP 是其中影响力最大的成果。
