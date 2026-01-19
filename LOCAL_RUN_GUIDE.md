# 本地运行指南

## 前置要求

在本地运行项目需要安装以下工具：

### 1. 安装 Rust

```bash
# 安装 rustup（Rust 工具链管理器）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 或者使用 Homebrew（macOS）
brew install rust

# 安装完成后，重新加载 shell 配置
source ~/.zshrc  # 或 source ~/.bashrc

# 验证安装
rustc --version
cargo --version
```

### 2. 安装 Docker（用于运行 PostgreSQL）

```bash
# macOS 使用 Homebrew
brew install --cask docker

# 或者下载 Docker Desktop: https://www.docker.com/products/docker-desktop

# 启动 Docker Desktop 应用
# 验证安装
docker --version
```

### 3. 安装 Node.js（前端已构建，但如需重新构建需要）

```bash
# 使用 Homebrew
brew install node

# 验证安装
node --version
npm --version
```

## 运行步骤

### 步骤 1: 启动 PostgreSQL 数据库

```bash
# 在后台运行 PostgreSQL 容器
docker run -d \
  --name mas-postgres \
  -p 5432:5432 \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DATABASE=postgres \
  postgres:latest

# 验证数据库是否运行
docker ps | grep mas-postgres
```

### 步骤 2: 生成配置文件

```bash
cd /Users/biwan-6/Desktop/测试/mas

# 生成默认配置文件
cargo run -- config generate > config.yaml

# 编辑配置文件，设置数据库连接
# 确保 database.uri 设置为: postgresql://postgres:postgres@localhost/postgres
```

### 步骤 3: 运行数据库迁移

```bash
# 运行数据库迁移
cargo run -- database migrate -c config.yaml
```

### 步骤 4: 运行服务器

```bash
# 运行服务器（包含 HTTP 服务器和后台工作进程）
cargo run -- server -c config.yaml

# 或者只运行 HTTP 服务器（不运行后台工作进程）
cargo run -- server -c config.yaml --no-worker
```

### 步骤 5: 访问应用

打开浏览器访问: http://localhost:8080/

## 快速启动脚本

你也可以创建一个启动脚本：

```bash
#!/bin/bash
# start-mas.sh

cd /Users/biwan-6/Desktop/测试/mas

# 检查并启动 PostgreSQL
if ! docker ps | grep -q mas-postgres; then
    echo "启动 PostgreSQL..."
    docker start mas-postgres || \
    docker run -d \
      --name mas-postgres \
      -p 5432:5432 \
      -e POSTGRES_USER=postgres \
      -e POSTGRES_PASSWORD=postgres \
      -e POSTGRES_DATABASE=postgres \
      postgres:latest
fi

# 等待数据库就绪
echo "等待数据库就绪..."
sleep 3

# 运行服务器
echo "启动 MAS 服务器..."
cargo run -- server -c config.yaml
```

使用方式：
```bash
chmod +x start-mas.sh
./start-mas.sh
```

## 常见问题

### 1. 数据库连接失败

确保 PostgreSQL 容器正在运行：
```bash
docker ps | grep mas-postgres
```

如果容器未运行，启动它：
```bash
docker start mas-postgres
```

### 2. 端口被占用

如果 8080 端口被占用，可以在 `config.yaml` 中修改端口：
```yaml
http:
  listeners:
    - bind: "127.0.0.1:8081"  # 改为其他端口
```

### 3. 编译错误

如果遇到编译错误，尝试：
```bash
# 更新 Rust 工具链
rustup update

# 清理并重新编译
cargo clean
cargo build
```

### 4. 前端资源未找到

前端已经构建在 `frontend/dist/` 目录中。确保 `config.yaml` 中的路径配置正确：
```yaml
templates:
  assets_manifest: "frontend/dist/manifest.json"
  
http:
  listeners:
    - resources:
        - type: assets
          path: "frontend/dist"
```

## 停止服务

```bash
# 停止服务器：按 Ctrl+C

# 停止 PostgreSQL 容器
docker stop mas-postgres

# 删除 PostgreSQL 容器（可选）
docker rm mas-postgres
```


