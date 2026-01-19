# 项目打包说明

## 📦 打包内容

项目已准备好，包含以下内容：

### ✅ 已完成的准备工作

1. **翻译文件修复**
   - ✅ `frontend/locales/zh-Hans.json` - JSON 格式已修复
   - ✅ `frontend/locales/en.json` - JSON 格式已修复
   - ✅ 翻译键 `frontend.account.title` 存在

2. **默认语言配置**
   - ✅ 前端默认语言：`zh-Hans`
   - ✅ HTML lang 属性：`zh-Hans`
   - ✅ 后端默认语言：`zh-Hans`

3. **前端构建**
   - ✅ 前端已构建到 `frontend/dist/`
   - ✅ 包含所有翻译文件（包括 zh-Hans）
   - ✅ Manifest 文件正确映射

### 📁 打包所需文件

项目根目录包含所有必需文件：

```
mas/
├── Dockerfile              # Docker 构建文件
├── docker-bake.hcl        # Docker Bake 配置
├── frontend/              # 前端源码和构建产物
│   ├── dist/              # 前端构建产物（已包含翻译文件）
│   ├── locales/           # 翻译文件源文件
│   └── ...
├── crates/                # Rust 后端源码
├── templates/             # 模板文件
├── translations/          # 后端翻译文件
├── policies/              # OPA 策略文件
└── ...
```

## 🚀 部署方式

### 方式一：使用 Docker（推荐）

```bash
# 1. 构建镜像
docker build -t mas:latest .

# 2. 生成配置文件
docker run --rm mas:latest config generate > config.yaml

# 3. 编辑配置文件
vim config.yaml
# 修改数据库 URI、public_base 等

# 4. 运行容器
docker run -d \
  --name mas \
  -p 8080:8080 \
  -v $(pwd)/config.yaml:/config.yaml:ro \
  mas:latest \
  server -c /config.yaml
```

### 方式二：使用预构建二进制

如果使用官方预构建二进制，需要手动准备资源文件：

```bash
# 1. 创建 share 目录
mkdir -p share/assets share/templates share/translations

# 2. 复制前端构建产物
cp frontend/dist/manifest.json share/
cp -r frontend/dist/* share/assets/
rm -f share/assets/index.html share/assets/manifest.json

# 3. 复制其他资源
cp policies/policy.wasm share/ 2>/dev/null || echo "需要先构建 policies"
cp -r templates/* share/templates/
cp -r translations/* share/translations/

# 4. 使用预构建二进制运行
./mas-cli server -c config.yaml
```

## ✅ 验证清单

部署前请确认：

- [ ] 前端已构建（`frontend/dist/` 存在）
- [ ] 翻译文件已修复（JSON 格式正确）
- [ ] 默认语言已设置为 `zh-Hans`
- [ ] 配置文件已生成并编辑
- [ ] 数据库已准备就绪

## 📝 注意事项

1. **翻译文件**
   - 已修复 JSON 格式错误
   - 默认语言设置为中文
   - 构建产物包含所有翻译文件

2. **Docker 构建**
   - 构建时会自动重新构建前端（包含修复的翻译文件）
   - 构建时会自动构建 OPA policies
   - 最终镜像包含所有必需文件

3. **部署后验证**
   - 访问 `http://your-server:8080/account/`
   - 检查页面是否显示 "您的账户" 而不是 `frontend.account.title`
   - 检查浏览器 Network 标签，确认翻译文件加载成功

## 🔧 故障排查

如果部署后翻译不显示：

1. 检查浏览器控制台是否有错误
2. 检查 Network 标签中翻译文件请求是否成功（200）
3. 检查 manifest.json 中 zh-Hans.json 的映射
4. 清除浏览器缓存

