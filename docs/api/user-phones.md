# 用户手机号管理 API 文档

本文档描述了用户信息关联手机号的管理 API。这些 API 允许管理员查看、添加和删除用户的手机号。

## 基础信息

- **基础路径**: `/api/admin/v1/user-phones`
- **认证**: 需要管理员权限（`urn:mas:admin` scope）
- **内容类型**: `application/json`

## 数据模型

### UserPhone（用户手机号）

```json
{
  "type": "user-phone",
  "id": "01040G2081040G2081040G2081",
  "attributes": {
    "created_at": "2024-01-01T00:00:00Z",
    "user_id": "02081040G2081040G2081040G2",
    "phone": "13800138000"
  },
  "links": {
    "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2081"
  }
}
```

**字段说明**:
- `id` (ULID): 手机号记录的唯一标识符
- `created_at` (ISO 8601): 手机号创建时间
- `user_id` (ULID): 所属用户的 ID
- `phone` (string): 手机号码（11 位数字，以 1 开头）

## API 端点

### 1. 获取用户手机号列表

获取用户手机号列表，支持分页和过滤。

**请求**:
```
GET /api/admin/v1/user-phones
```

**查询参数**:

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `page[first]` | integer | 否 | 获取前 N 条记录 |
| `page[last]` | integer | 否 | 获取后 N 条记录 |
| `page[after]` | ULID | 否 | 从指定 ID 之后开始获取 |
| `page[before]` | ULID | 否 | 从指定 ID 之前开始获取 |
| `count` | string | 否 | 是否返回总数（`true`/`false`/`only`） |
| `filter[user]` | ULID | 否 | 过滤指定用户的手机号 |
| `filter[phone]` | string | 否 | 过滤指定手机号 |

**响应示例** (200 OK):

```json
{
  "meta": {
    "count": 2
  },
  "data": [
    {
      "type": "user-phone",
      "id": "01040G2081040G2081040G2081",
      "attributes": {
        "created_at": "2024-01-01T00:00:00Z",
        "user_id": "02081040G2081040G2081040G2",
        "phone": "13800138000"
      },
      "links": {
        "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2081"
      },
      "meta": {
        "page": {
          "cursor": "01040G2081040G2081040G2081"
        }
      }
    },
    {
      "type": "user-phone",
      "id": "01040G2081040G2081040G2082",
      "attributes": {
        "created_at": "2024-01-02T00:00:00Z",
        "user_id": "02081040G2081040G2081040G2",
        "phone": "13900139000"
      },
      "links": {
        "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2082"
      },
      "meta": {
        "page": {
          "cursor": "01040G2081040G2081040G2082"
        }
      }
    }
  ],
  "links": {
    "self": "/api/admin/v1/user-phones?page[first]=10",
    "first": "/api/admin/v1/user-phones?page[first]=10",
    "last": "/api/admin/v1/user-phones?page[last]=10",
    "next": "/api/admin/v1/user-phones?page[after]=01040G2081040G2081040G2082&page[first]=10"
  }
}
```

**错误响应**:

- `404 Not Found`: 指定的用户不存在
  ```json
  {
    "errors": [
      {
        "title": "User ID 00000000000000000000000000 not found"
      }
    ]
  }
  ```

**示例请求**:

```bash
# 获取所有手机号
curl -X GET "https://example.com/api/admin/v1/user-phones" \
  -H "Authorization: Bearer <token>"

# 获取指定用户的手机号
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[user]=02081040G2081040G2081040G2" \
  -H "Authorization: Bearer <token>"

# 查找指定手机号
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[phone]=13800138000" \
  -H "Authorization: Bearer <token>"
```

---

### 2. 获取单个手机号详情

获取指定手机号的详细信息。

**请求**:
```
GET /api/admin/v1/user-phones/{id}
```

**路径参数**:

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `id` | ULID | 是 | 手机号记录的 ID |

**响应示例** (200 OK):

```json
{
  "data": {
    "type": "user-phone",
    "id": "01040G2081040G2081040G2081",
    "attributes": {
      "created_at": "2024-01-01T00:00:00Z",
      "user_id": "02081040G2081040G2081040G2",
      "phone": "13800138000"
    },
    "links": {
      "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2081"
    }
  },
  "links": {
    "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2081"
  }
}
```

**错误响应**:

- `404 Not Found`: 手机号不存在
  ```json
  {
    "errors": [
      {
        "title": "User phone ID 00000000000000000000000000 not found"
      }
    ]
  }
  ```

**示例请求**:

```bash
curl -X GET "https://example.com/api/admin/v1/user-phones/01040G2081040G2081040G2081" \
  -H "Authorization: Bearer <token>"
```

---

### 3. 添加手机号

为用户添加一个新的手机号。

**请求**:
```
POST /api/admin/v1/user-phones
```

**请求体**:

```json
{
  "user_id": "02081040G2081040G2081040G2",
  "phone": "13800138000"
}
```

**字段说明**:

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `user_id` | ULID | 是 | 用户的 ID |
| `phone` | string | 是 | 手机号码（11 位数字，以 1 开头） |

**手机号验证规则**:
- 必须是 11 位数字
- 必须以 1 开头
- 仅支持中国大陆手机号格式

**响应示例** (201 Created):

```json
{
  "data": {
    "type": "user-phone",
    "id": "01040G2081040G2081040G2081",
    "attributes": {
      "created_at": "2024-01-01T00:00:00Z",
      "user_id": "02081040G2081040G2081040G2",
      "phone": "13800138000"
    },
    "links": {
      "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2081"
    }
  },
  "links": {
    "self": "/api/admin/v1/user-phones/01040G2081040G2081040G2081"
  }
}
```

**错误响应**:

- `400 Bad Request`: 手机号格式无效
  ```json
  {
    "errors": [
      {
        "title": "Phone \"invalid-phone\" is not valid"
      }
    ]
  }
  ```

- `404 Not Found`: 用户不存在
  ```json
  {
    "errors": [
      {
        "title": "User ID 00000000000000000000000000 not found"
      }
    ]
  }
  ```

- `409 Conflict`: 手机号已被使用
  ```json
  {
    "errors": [
      {
        "title": "User phone \"13800138000\" already in use"
      }
    ]
  }
  ```

**示例请求**:

```bash
curl -X POST "https://example.com/api/admin/v1/user-phones" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "02081040G2081040G2081040G2",
    "phone": "13800138000"
  }'
```

**注意事项**:
- 此端点会忽略任何策略限制，允许管理员直接添加手机号
- 添加手机号后，系统会自动调度任务更新用户信息

---

### 4. 删除手机号

删除指定的手机号。

**请求**:
```
DELETE /api/admin/v1/user-phones/{id}
```

**路径参数**:

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `id` | ULID | 是 | 手机号记录的 ID |

**响应示例** (204 No Content):

无响应体

**错误响应**:

- `404 Not Found`: 手机号不存在
  ```json
  {
    "errors": [
      {
        "title": "User phone ID 00000000000000000000000000 not found"
      }
    ]
  }
  ```

**示例请求**:

```bash
curl -X DELETE "https://example.com/api/admin/v1/user-phones/01040G2081040G2081040G2081" \
  -H "Authorization: Bearer <token>"
```

**注意事项**:
- 删除手机号后，系统会自动调度任务更新用户信息

---

## 使用场景示例

### 场景 1: 查看用户的所有手机号

```bash
# 1. 获取用户 ID（假设为 02081040G2081040G2081040G2）
USER_ID="02081040G2081040G2081040G2"

# 2. 查询该用户的所有手机号
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[user]=${USER_ID}" \
  -H "Authorization: Bearer <token>"
```

### 场景 2: 为用户添加手机号

```bash
curl -X POST "https://example.com/api/admin/v1/user-phones" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "02081040G2081040G2081040G2",
    "phone": "13800138000"
  }'
```

### 场景 3: 删除用户的手机号

```bash
# 1. 先查询获取手机号 ID
PHONE_ID="01040G2081040G2081040G2081"

# 2. 删除手机号
curl -X DELETE "https://example.com/api/admin/v1/user-phones/${PHONE_ID}" \
  -H "Authorization: Bearer <token>"
```

### 场景 4: 检查手机号是否已被使用

```bash
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[phone]=13800138000" \
  -H "Authorization: Bearer <token>"
```

如果返回空数组，说明手机号未被使用；如果返回数据，说明已被使用。

---

## 错误码说明

| HTTP 状态码 | 说明 |
|------------|------|
| 200 | 请求成功 |
| 201 | 资源创建成功 |
| 204 | 资源删除成功（无响应体） |
| 400 | 请求参数错误（如手机号格式无效） |
| 404 | 资源不存在（用户或手机号不存在） |
| 409 | 资源冲突（手机号已被使用） |
| 500 | 服务器内部错误 |

---

## 相关 API

- [用户管理 API](./users.md)
- [用户邮箱管理 API](./user-emails.md)

---

## 版本信息

- **API 版本**: v1
- **引入版本**: MAS 1.x
- **最后更新**: 2025-01-13
