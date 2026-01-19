# 构建 Docker 镜像

## 简单构建

```bash
# 在项目根目录执行
docker build -t mas:latest .
```

## 构建过程说明

Dockerfile 会自动完成以下步骤：

1. **构建前端** (`frontend` 阶段)
   - 安装 Node.js 依赖
   - 构建前端（包含你修复的翻译文件）
   - 将构建产物复制到 `/share/assets/`

2. **构建 OPA Policies** (`policy` 阶段)
   - 下载 Open Policy Agent
   - 编译 policies 为 `policy.wasm`

3. **构建后端** (`builder` 阶段)
   - 安装 Rust 工具链
   - 编译 Rust 后端为二进制文件

4. **打包最终镜像** (`runtime` 阶段)
   - 使用 distroless 基础镜像
   - 包含所有必需的文件：
     - `/usr/local/bin/mas-cli` - 可执行文件
     - `/usr/local/share/mas-cli/` - 资源文件（前端、模板、翻译等）

## 构建时间

- 首次构建：10-30 分钟（取决于网络和硬件）
- 后续构建：5-15 分钟（利用 Docker 缓存）

## 验证构建

```bash
# 检查镜像是否创建成功
docker images | grep mas

# 测试运行（生成配置）
docker run --rm mas:latest config generate

# 查看镜像信息
docker inspect mas:latest
```

## 使用构建的镜像

```bash
# 运行容器
docker run -d \
  --name mas \
  -p 8080:8080 \
  -v $(pwd)/config.yaml:/config.yaml:ro \
  mas:latest \
  server -c /config.yaml
```

