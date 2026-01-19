# 用户注册流程文档（中文版）

## 概述

本文档详细描述了 MAS (Matrix Authentication Service) 项目的用户注册流程，包括所有涉及的接口、调用方式、参数和响应。

**基础路径**: 所有注册相关的接口都在 `/register` 路径下  
**认证要求**: 注册流程不需要认证，但需要 CSRF Token 保护

---

## 注册流程总览

用户注册是一个多步骤流程，包含以下步骤（根据配置可能有所不同）：

1. **注册入口** - 选择注册方式
2. **密码注册** - 填写基本信息（用户名、密码、手机号等）
3. **验证手机号** - 验证手机验证码（必需，系统强制要求）
4. **验证邮箱** - 验证邮箱验证码（可选，仅在提供邮箱时）
5. **注册令牌** - 输入注册令牌（如果配置要求）
6. **显示名称** - 设置显示名称
7. **完成注册** - 创建用户账户并登录

---

## 详细流程步骤

### 步骤 1: 注册入口

#### 接口信息

- **路径**: `GET /register`
- **方法**: GET
- **说明**: 显示注册页面，根据配置决定是否直接跳转到密码注册或上游 OAuth2 注册

#### 查询参数

| 参数 | 类型 | 说明 | 示例 |
|------|------|------|------|
| `post_auth_action` | JSON | 可选，注册完成后的操作 | `{"type": "continue_grant", "data": "..."}` |

#### 响应行为

根据配置不同，可能的行为：

1. **如果用户已登录**: 直接跳转到 `post_auth_action` 指定的目标或首页
2. **如果密码注册禁用且只有一个上游 OAuth2 提供商**: 直接跳转到 OAuth2 授权流程
3. **如果密码注册启用且没有上游提供商**: 直接跳转到密码注册页面
4. **其他情况**: 显示注册选择页面

#### cURL 示例

```bash
# 访问注册页面
curl -X GET "https://example.com/register" \
  -H "Cookie: session=..."
```

---

### 步骤 2: 密码注册

#### 接口信息

- **路径**: `GET /register/password` 和 `POST /register/password`
- **方法**: GET（显示表单）、POST（提交表单）
- **说明**: 用户填写用户名、密码、手机号等基本信息

#### GET 请求 - 显示注册表单

**查询参数**:

| 参数 | 类型 | 说明 |
|------|------|------|
| `username` | string | 可选，预填的用户名 |
| `post_auth_action` | JSON | 可选，注册完成后的操作 |

#### POST 请求 - 提交注册信息

**请求体** (Content-Type: `application/x-www-form-urlencoded`):

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `username` | string | ✅ | 用户名（必须符合 Matrix 用户名规范） |
| `password` | string | ✅ | 密码 |
| `password_confirm` | string | ✅ | 确认密码（必须与 password 相同） |
| `phone` | string | ✅ | 手机号（必需，系统要求手机验证） |
| `accept_terms` | string | 可选 | 接受服务条款（如果配置了 TOS URI） |
| `csrf` | string | ✅ | CSRF Token（从 GET 请求的页面中获取） |
| `captcha` | string | 可选 | 验证码（如果配置了验证码） |

**用户名验证规则**:
- 不能为空
- 不能全为数字
- 只能包含小写字母、数字和字符 `.`, `=`, `_`, `/`, `-`
- 不能超过 255 个字符（包括服务器域名）
- 不能是已存在的用户名
- 不能是保留的用户名（如果配置了保留列表）
- 必须符合策略规则（通过 Rego 策略检查）

**响应**:
- **成功**: 302 重定向到 `/register/steps/{registration_id}/finish`
- **失败**: 200 返回注册表单页面（带错误信息）

#### cURL 示例

```bash
# 1. 获取注册表单（包含 CSRF Token）
curl -X GET "https://example.com/register/password" \
  -H "Cookie: session=..." \
  -c cookies.txt

# 2. 从响应中提取 CSRF Token，然后提交注册信息
curl -X POST "https://example.com/register/password" \
  -H "Cookie: session=..." \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -b cookies.txt \
  -d "username=alice" \
  -d "password=SecurePass123!" \
  -d "password_confirm=SecurePass123!" \
  -d "phone=13800138000" \
  -d "csrf=YOUR_CSRF_TOKEN"
```

**后端处理逻辑**:
1. 验证表单数据（用户名格式、密码匹配等）
2. 检查速率限制
3. 验证手机号是否提供（必需）
4. 创建用户注册会话（`UserRegistration`）
5. 创建手机验证会话并调度发送验证码任务（必需）
6. 如果配置了服务条款，设置 TOS URL
7. 哈希密码并保存到注册会话
8. 将注册会话 ID 保存到 Cookie
9. 重定向到完成页面

---

### 步骤 3: 验证手机号

#### 接口信息

- **路径**: `GET /register/steps/{id}/verify-phone` 和 `POST /register/steps/{id}/verify-phone`
- **方法**: GET（显示验证码输入页面）、POST（提交验证码）
- **说明**: 验证用户提供的手机验证码

#### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 注册会话 ID（从步骤 2 的重定向 URL 中获取） |

#### GET 请求 - 显示验证码输入页面

**响应**: 200 返回验证码输入页面

#### POST 请求 - 提交验证码

**请求体** (Content-Type: `application/x-www-form-urlencoded`):

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `code` | string | ✅ | 手机验证码 |
| `csrf` | string | ✅ | CSRF Token |

**响应**:
- **成功**: 302 重定向到 `/register/steps/{id}/finish`
- **失败**: 200 返回验证码输入页面（带错误信息）

**验证逻辑**:
1. 检查速率限制（防止暴力破解）
2. 查找匹配的验证码
3. 如果验证码正确，标记手机验证为完成
4. 重定向到完成页面

#### cURL 示例

```bash
# 1. 获取验证码输入页面
REGISTRATION_ID="01ABC..."
curl -X GET "https://example.com/register/steps/${REGISTRATION_ID}/verify-phone" \
  -H "Cookie: session=..." \
  -b cookies.txt

# 2. 提交验证码
curl -X POST "https://example.com/register/steps/${REGISTRATION_ID}/verify-phone" \
  -H "Cookie: session=..." \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -b cookies.txt \
  -d "code=123456" \
  -d "csrf=YOUR_CSRF_TOKEN"
```

---

### 步骤 4: 验证邮箱（可选）

#### 接口信息

- **路径**: `GET /register/steps/{id}/verify-email` 和 `POST /register/steps/{id}/verify-email`
- **方法**: GET（显示验证码输入页面）、POST（提交验证码）
- **说明**: 验证用户提供的邮箱验证码（如果注册时提供了邮箱）

#### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 注册会话 ID |

#### POST 请求 - 提交验证码

**请求体** (Content-Type: `application/x-www-form-urlencoded`):

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `code` | string | ✅ | 邮箱验证码 |
| `csrf` | string | ✅ | CSRF Token |

**响应**:
- **成功**: 302 重定向到 `/register/steps/{id}/finish`
- **失败**: 200 返回验证码输入页面（带错误信息）

#### cURL 示例

```bash
curl -X POST "https://example.com/register/steps/${REGISTRATION_ID}/verify-email" \
  -H "Cookie: session=..." \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -b cookies.txt \
  -d "code=123456" \
  -d "csrf=YOUR_CSRF_TOKEN"
```

---

### 步骤 5: 注册令牌（如果配置要求）

#### 接口信息

- **路径**: `GET /register/steps/{id}/registration-token` 和 `POST /register/steps/{id}/registration-token`
- **方法**: GET（显示令牌输入页面）、POST（提交令牌）
- **说明**: 如果服务器配置要求注册令牌，用户需要在此步骤输入有效的注册令牌

#### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 注册会话 ID |

#### POST 请求 - 提交注册令牌

**请求体** (Content-Type: `application/x-www-form-urlencoded`):

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `token` | string | ✅ | 注册令牌 |
| `csrf` | string | ✅ | CSRF Token |

**响应**:
- **成功**: 302 重定向到 `/register/steps/{id}/finish`
- **失败**: 200 返回令牌输入页面（带错误信息）

**验证逻辑**:
1. 查找注册令牌
2. 检查令牌是否有效（未过期且未使用）
3. 将令牌关联到注册会话
4. 重定向到完成页面

#### cURL 示例

```bash
curl -X POST "https://example.com/register/steps/${REGISTRATION_ID}/registration-token" \
  -H "Cookie: session=..." \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -b cookies.txt \
  -d "token=YOUR_REGISTRATION_TOKEN" \
  -d "csrf=YOUR_CSRF_TOKEN"
```

---

### 步骤 6: 设置显示名称

#### 接口信息

- **路径**: `GET /register/steps/{id}/display-name` 和 `POST /register/steps/{id}/display-name`
- **方法**: GET（显示名称输入页面）、POST（提交显示名称）
- **说明**: 用户设置显示名称（可选，可以跳过使用用户名作为默认值）

#### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 注册会话 ID |

#### POST 请求 - 提交显示名称

**请求体** (Content-Type: `application/x-www-form-urlencoded`):

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `action` | string | ✅ | `set` 或 `skip` |
| `display_name` | string | 条件必填 | 如果 action 为 `set`，则必填（1-255 字符） |
| `csrf` | string | ✅ | CSRF Token |

**响应**:
- **成功**: 302 重定向到 `/register/steps/{id}/finish`
- **失败**: 200 返回名称输入页面（带错误信息）

**处理逻辑**:
- 如果 `action` 为 `set`: 使用用户提供的显示名称
- 如果 `action` 为 `skip`: 使用用户名作为默认显示名称

#### cURL 示例

```bash
# 设置显示名称
curl -X POST "https://example.com/register/steps/${REGISTRATION_ID}/display-name" \
  -H "Cookie: session=..." \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -b cookies.txt \
  -d "action=set" \
  -d "display_name=Alice" \
  -d "csrf=YOUR_CSRF_TOKEN"

# 跳过（使用用户名作为显示名称）
curl -X POST "https://example.com/register/steps/${REGISTRATION_ID}/display-name" \
  -H "Cookie: session=..." \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -b cookies.txt \
  -d "action=skip" \
  -d "csrf=YOUR_CSRF_TOKEN"
```

---

### 步骤 7: 完成注册

#### 接口信息

- **路径**: `GET /register/steps/{id}/finish`
- **方法**: GET
- **说明**: 完成注册流程，创建用户账户并自动登录

#### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 注册会话 ID |

#### 处理逻辑

此步骤会执行以下操作（按顺序）：

1. **验证注册会话**:
   - 检查注册会话是否已过期（默认 1 小时）
   - 检查注册会话是否属于当前浏览器（通过 Cookie 验证）
   - 检查用户名是否已被占用
   - 检查用户名在 Matrix 服务器上是否可用

2. **验证必需步骤**:
   - 如果配置要求注册令牌，检查是否已提供
   - **检查手机验证是否完成（必需，系统强制要求）**
   - 如果提供了邮箱，检查邮箱验证是否完成（可选）
   - 检查显示名称是否已设置

3. **完成注册**:
   - 标记注册会话为已完成
   - 如果使用了注册令牌，标记令牌为已使用
   - 创建用户账户（`User`）
   - 创建浏览器会话（`BrowserSession`）
   - 创建用户手机号记录（手机验证是必需的）
   - 如果提供了密码，创建用户密码记录并认证会话
   - 如果使用了上游 OAuth2，关联 OAuth 链接到用户
   - 如果配置了服务条款，记录用户接受条款
   - 调度用户配置任务（`ProvisionUserJob`），包括设置显示名称

4. **自动登录**:
   - 设置浏览器会话 Cookie
   - 重定向到 `post_auth_action` 指定的目标或首页

#### 响应

- **成功**: 302 重定向到目标页面（通常是首页或 OAuth2 授权继续流程）
- **失败**: 
  - 如果注册已过期: 返回错误
  - 如果缺少必需步骤: 重定向到相应的步骤页面
  - 如果用户名已被占用: 返回错误

#### cURL 示例

```bash
curl -X GET "https://example.com/register/steps/${REGISTRATION_ID}/finish" \
  -H "Cookie: session=..." \
  -b cookies.txt \
  -L  # 跟随重定向
```

---

## 完整注册流程示例

以下是一个完整的注册流程示例（使用 cURL）：

```bash
# 设置变量
BASE_URL="https://example.com"
USERNAME="alice"
PASSWORD="SecurePass123!"
PHONE="13800138000"
COOKIE_FILE="cookies.txt"

# 步骤 1: 访问注册页面
curl -X GET "${BASE_URL}/register" \
  -c ${COOKIE_FILE}

# 步骤 2: 获取密码注册表单（包含 CSRF Token）
CSRF_TOKEN=$(curl -X GET "${BASE_URL}/register/password" \
  -b ${COOKIE_FILE} \
  -c ${COOKIE_FILE} \
  | grep -oP 'name="csrf" value="\K[^"]+')

# 步骤 3: 提交注册信息
RESPONSE=$(curl -X POST "${BASE_URL}/register/password" \
  -b ${COOKIE_FILE} \
  -c ${COOKIE_FILE} \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d "username=${USERNAME}" \
  -d "password=${PASSWORD}" \
  -d "password_confirm=${PASSWORD}" \
  -d "phone=${PHONE}" \
  -d "csrf=${CSRF_TOKEN}" \
  -L -w "%{url_effective}")

# 从重定向 URL 中提取注册 ID
REGISTRATION_ID=$(echo ${RESPONSE} | grep -oP '/register/steps/\K[^/]+')

# 步骤 4: 获取手机验证页面
curl -X GET "${BASE_URL}/register/steps/${REGISTRATION_ID}/verify-phone" \
  -b ${COOKIE_FILE} \
  -c ${COOKIE_FILE}

# 步骤 5: 提交手机验证码（需要从短信中获取）
read -p "请输入手机验证码: " VERIFICATION_CODE
curl -X POST "${BASE_URL}/register/steps/${REGISTRATION_ID}/verify-phone" \
  -b ${COOKIE_FILE} \
  -c ${COOKIE_FILE} \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d "code=${VERIFICATION_CODE}" \
  -d "csrf=${CSRF_TOKEN}" \
  -L

# 步骤 6: 设置显示名称（可选）
curl -X POST "${BASE_URL}/register/steps/${REGISTRATION_ID}/display-name" \
  -b ${COOKIE_FILE} \
  -c ${COOKIE_FILE} \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d "action=set" \
  -d "display_name=Alice" \
  -d "csrf=${CSRF_TOKEN}" \
  -L

# 步骤 7: 完成注册
curl -X GET "${BASE_URL}/register/steps/${REGISTRATION_ID}/finish" \
  -b ${COOKIE_FILE} \
  -c ${COOKIE_FILE} \
  -L
```

---

## 数据模型

### UserRegistration（用户注册会话）

注册流程中的核心数据结构，存储在数据库中：

```typescript
interface UserRegistration {
  id: string;                    // ULID
  username: string;               // 用户名
  created_at: string;             // 创建时间
  completed_at: string | null;   // 完成时间
  ip_address: string;             // 注册时的 IP 地址
  user_agent: string;             // 用户代理
  post_auth_action: object | null; // 注册完成后的操作
  email_authentication_id: string | null; // 邮箱验证 ID
  phone_authentication_id: string | null; // 手机验证 ID
  user_registration_token_id: string | null; // 注册令牌 ID
  upstream_oauth_authorization_session_id: string | null; // 上游 OAuth 会话 ID
  display_name: string | null;    // 显示名称
  terms_url: string | null;       // 服务条款 URL
  password: {                     // 密码信息
    version: number;
    hashed_password: string;
  } | null;
}
```

---

## 策略检查

注册流程会通过 Rego 策略引擎进行验证，策略文件位于 `policies/register/register.rego`。

### 用户名验证规则

- 不能为空
- 不能全为数字
- 只能包含小写字母、数字和字符 `.`, `=`, `_`, `/`, `-`
- 不能超过 255 个字符（包括服务器域名）
- 不能是保留的用户名（如果配置了保留列表）
- 必须符合允许的用户名列表（如果配置了）

### 注册方法验证

- 必须指定注册方法（`password` 或 `upstream-oauth2`）
- 请求者不能是被禁止的

### 邮箱验证（如果提供）

- 通过邮箱策略验证邮箱格式和规则

---

## 错误处理

### 常见错误

1. **用户名已存在**: 返回注册表单，显示用户名已存在的错误
2. **密码不匹配**: 返回注册表单，显示密码不匹配的错误
3. **验证码错误**: 返回验证码输入页面，显示验证码错误
4. **速率限制**: 返回相应页面，显示速率限制错误
5. **注册会话过期**: 返回错误页面（注册会话默认 1 小时过期）
6. **策略违反**: 返回注册表单，显示策略违反的错误信息

### HTTP 状态码

| 状态码 | 说明 |
|--------|------|
| 200 | 成功（返回表单页面） |
| 302 | 重定向（流程继续） |
| 400 | 请求参数错误 |
| 403 | 策略违反或权限不足 |
| 404 | 注册会话不存在 |
| 429 | 速率限制 |
| 500 | 服务器内部错误 |

---

## 配置选项

注册流程的行为可以通过以下配置选项控制：

- `password_registration_enabled`: 是否启用密码注册
- `registration_token_required`: 是否要求注册令牌
- `tos_uri`: 服务条款 URI（如果设置，用户必须接受）
- `captcha`: 验证码配置
- `registration.allowed_usernames`: 允许的用户名列表
- `registration.banned_usernames`: 禁止的用户名列表

---

## 安全考虑

1. **CSRF 保护**: 所有 POST 请求都需要 CSRF Token
2. **速率限制**: 防止暴力破解和滥用
3. **密码哈希**: 使用安全的密码哈希算法
4. **会话管理**: 注册会话存储在加密的 Cookie 中
5. **验证码**: 支持验证码防止自动化注册
6. **策略引擎**: 使用 Rego 策略引擎进行灵活的验证规则

---

## 相关文档

- [用户管理 API](./users.md)
- [用户手机号管理 API](./user-phones-zh.md)
- [用户邮箱管理 API](./user-emails.md)
- [完整的 OpenAPI 规范](../api/spec.json)
- [策略配置文档](../../docs/reference/configuration.md)

---

**最后更新**: 2025-01-13
