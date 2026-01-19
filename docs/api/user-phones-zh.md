# 用户手机号管理 API 文档（中文版）

## 概述

用户手机号管理 API 提供了对用户手机号的完整 CRUD 操作，包括查询、添加和删除功能。

**基础路径**: `/api/admin/v1/user-phones`  
**认证要求**: 需要管理员权限（Bearer Token，scope: `urn:mas:admin`）

---

## API 端点总览

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/admin/v1/user-phones` | 获取手机号列表（支持分页和过滤） |
| GET | `/api/admin/v1/user-phones/{id}` | 获取单个手机号详情 |
| POST | `/api/admin/v1/user-phones` | 添加手机号 |
| DELETE | `/api/admin/v1/user-phones/{id}` | 删除手机号 |

---

## 1. 获取手机号列表

### 请求

```http
GET /api/admin/v1/user-phones?filter[user]={userId}&page[first]=10&count=false
```

### 查询参数

| 参数 | 类型 | 说明 | 示例 |
|------|------|------|------|
| `filter[user]` | ULID | 过滤指定用户的手机号 | `filter[user]=01ABC...` |
| `filter[phone]` | string | 过滤指定手机号 | `filter[phone]=13800138000` |
| `page[first]` | integer | 获取前 N 条记录 | `page[first]=10` |
| `page[after]` | ULID | 从指定 ID 之后开始 | `page[after]=01ABC...` |
| `count` | string | 是否返回总数 | `count=true` / `count=only` |

### 响应示例

```json
{
  "meta": {
    "count": 1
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
      }
    }
  ],
  "links": {
    "self": "/api/admin/v1/user-phones?filter[user]=02081040G2081040G2081040G2&page[first]=10"
  }
}
```

### cURL 示例

```bash
# 获取用户的所有手机号
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[user]=02081040G2081040G2081040G2" \
  -H "Authorization: Bearer YOUR_TOKEN"
```

---

## 2. 获取单个手机号详情

### 请求

```http
GET /api/admin/v1/user-phones/{id}
```

### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 手机号记录的 ID |

### 响应示例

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
  }
}
```

### cURL 示例

```bash
curl -X GET "https://example.com/api/admin/v1/user-phones/01040G2081040G2081040G2081" \
  -H "Authorization: Bearer YOUR_TOKEN"
```

---

## 3. 添加手机号

### 请求

```http
POST /api/admin/v1/user-phones
Content-Type: application/json
```

### 请求体

```json
{
  "user_id": "02081040G2081040G2081040G2",
  "phone": "13800138000"
}
```

### 字段说明

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `user_id` | ULID | ✅ | 用户的 ID |
| `phone` | string | ✅ | 手机号码（11 位数字，以 1 开头） |

### 手机号格式要求

- ✅ 必须是 11 位数字
- ✅ 必须以 1 开头
- ✅ 仅支持中国大陆手机号格式
- ❌ 示例：`13800138000` ✅ | `1234567890` ❌ | `1380013800` ❌

### 响应示例（201 Created）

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
  }
}
```

### 错误响应

**400 Bad Request** - 手机号格式无效
```json
{
  "errors": [
    {
      "title": "Phone \"invalid-phone\" is not valid"
    }
  ]
}
```

**404 Not Found** - 用户不存在
```json
{
  "errors": [
    {
      "title": "User ID 00000000000000000000000000 not found"
    }
  ]
}
```

**409 Conflict** - 手机号已被使用
```json
{
  "errors": [
    {
      "title": "User phone \"13800138000\" already in use"
    }
  ]
}
```

### cURL 示例

```bash
curl -X POST "https://example.com/api/admin/v1/user-phones" \
  -H "Authorization: Bearer YOUR_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "02081040G2081040G2081040G2",
    "phone": "13800138000"
  }'
```

---

## 4. 删除手机号

### 请求

```http
DELETE /api/admin/v1/user-phones/{id}
```

### 路径参数

| 参数 | 类型 | 说明 |
|------|------|------|
| `id` | ULID | 手机号记录的 ID |

### 响应示例（204 No Content）

无响应体

### 错误响应

**404 Not Found** - 手机号不存在
```json
{
  "errors": [
    {
      "title": "User phone ID 00000000000000000000000000 not found"
    }
  ]
}
```

### cURL 示例

```bash
curl -X DELETE "https://example.com/api/admin/v1/user-phones/01040G2081040G2081040G2081" \
  -H "Authorization: Bearer YOUR_TOKEN"
```

---

## 常见使用场景

### 场景 1: 查看用户的所有手机号

```bash
USER_ID="02081040G2081040G2081040G2"
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[user]=${USER_ID}" \
  -H "Authorization: Bearer YOUR_TOKEN"
```

### 场景 2: 检查手机号是否已被使用

```bash
PHONE="13800138000"
curl -X GET "https://example.com/api/admin/v1/user-phones?filter[phone]=${PHONE}" \
  -H "Authorization: Bearer YOUR_TOKEN"
```

如果返回空数组 `[]`，说明手机号未被使用；如果返回数据，说明已被使用。

### 场景 3: 为用户添加手机号

```bash
curl -X POST "https://example.com/api/admin/v1/user-phones" \
  -H "Authorization: Bearer YOUR_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "02081040G2081040G2081040G2",
    "phone": "13800138000"
  }'
```

### 场景 4: 删除用户的手机号

```bash
# 1. 先查询获取手机号 ID
PHONE_ID="01040G2081040G2081040G2081"

# 2. 删除手机号
curl -X DELETE "https://example.com/api/admin/v1/user-phones/${PHONE_ID}" \
  -H "Authorization: Bearer YOUR_TOKEN"
```

---

## 数据模型

### UserPhone 对象

```typescript
interface UserPhone {
  type: "user-phone";
  id: string;              // ULID 格式
  attributes: {
    created_at: string;    // ISO 8601 格式时间
    user_id: string;       // ULID 格式
    phone: string;         // 11 位数字，以 1 开头
  };
  links: {
    self: string;         // 资源自身链接
  };
}
```

---

## HTTP 状态码

| 状态码 | 说明 |
|--------|------|
| 200 | 请求成功 |
| 201 | 资源创建成功 |
| 204 | 资源删除成功（无响应体） |
| 400 | 请求参数错误（手机号格式无效） |
| 404 | 资源不存在 |
| 409 | 资源冲突（手机号已被使用） |
| 500 | 服务器内部错误 |

---

## 注意事项

1. **手机号格式**: 仅支持中国大陆手机号格式（11 位数字，以 1 开头）
2. **唯一性**: 每个手机号只能关联一个用户
3. **权限**: 需要管理员权限才能访问这些 API
4. **策略限制**: 添加手机号时会忽略策略限制，允许管理员直接添加
5. **自动更新**: 添加或删除手机号后，系统会自动调度任务更新用户信息

---

## 相关文档

- [用户管理 API](./users.md)
- [用户邮箱管理 API](./user-emails.md)
- [完整的 OpenAPI 规范](../api/spec.json)

---

**最后更新**: 2025-01-13
