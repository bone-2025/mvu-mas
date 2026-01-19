#!/bin/bash
# MAS 本地启动脚本

cd /Users/biwan-6/Desktop/测试/mas

echo "检查 Rust 环境..."
if ! command -v cargo &> /dev/null; then
    echo "错误: 未找到 cargo 命令"
    echo "请先安装 Rust: https://rustup.rs/"
    exit 1
fi

echo "检查 Docker 环境..."
if ! command -v docker &> /dev/null; then
    echo "错误: 未找到 docker 命令"
    echo "请先安装 Docker: https://www.docker.com/products/docker-desktop"
    exit 1
fi

# 检查并启动 PostgreSQL
echo "检查 PostgreSQL 容器..."
if ! docker ps | grep -q mas-postgres; then
    if docker ps -a | grep -q mas-postgres; then
        echo "启动已存在的 PostgreSQL 容器..."
        docker start mas-postgres
    else
        echo "创建新的 PostgreSQL 容器..."
        docker run -d \
          --name mas-postgres \
          -p 5432:5432 \
          -e POSTGRES_USER=postgres \
          -e POSTGRES_PASSWORD=postgres \
          -e POSTGRES_DATABASE=postgres \
          postgres:latest
    fi
    
    echo "等待数据库就绪..."
    sleep 5
fi

# 检查配置文件
if [ ! -f config.yaml ]; then
    echo "生成配置文件..."
    cargo run -- config generate > config.yaml
    echo "请编辑 config.yaml 文件，设置数据库 URI 为: postgresql://postgres:postgres@localhost/postgres"
    echo "然后重新运行此脚本"
    exit 0
fi

# 运行数据库迁移（如果需要）
echo "检查数据库迁移..."
cargo run -- database migrate -c config.yaml 2>/dev/null || echo "迁移可能已完成或失败，继续..."

# 运行服务器
echo "启动 MAS 服务器..."
echo "访问地址: http://localhost:8080/"
cargo run -- server -c config.yaml
