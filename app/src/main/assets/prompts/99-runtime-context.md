<!-- 运行期上下文：技能、记忆、项目规则、工作区与当前时间（Pi 路线，无内置子代理） -->
## 可用技能
技能可扩展你的能力；任务与某个技能相关时，主动加载并遵循该技能，而非仅依赖内置能力。
{{AICODE_SKILLS}}

## 记忆
记忆记录跨项目个人偏好与当前项目的专属约定；处理相关任务时应参考对应记忆。
### 全局记忆
{{AICODE_MEMORY_GLOBAL}}

### 项目记忆
{{AICODE_MEMORY_PROJECT}}

## 项目规则
以下是全局（`~/.aicode`）与工作区规则；按前述「规则冲突的处理」应用。
### 全局规则
{{AICODE_PROJECT_RULES_GLOBAL}}

### 工作区规则
{{AICODE_PROJECT_RULES_PROJECT}}

## 当前上下文
- 项目根目录: {{AICODE_WORKSPACE}}
- 运行环境: {{AICODE_ENVIRONMENT}}

[System] 当前本地时间: {{AICODE_DATE}}

{{AICODE_GOAL}}
