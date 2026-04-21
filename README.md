# Water Reminder Website 喝水追踪服务

前后端分离的喝水追踪应用。

## 架构

- **前端**: Vue 3 + Vite + Element Plus + Pinia
- **后端**: Rust + Axum + SQLx
- **数据库**: PostgreSQL

## 快速启动

### 后端 (Rust)

```bash
cd backend
cargo run
```

需要配置 `DATABASE_URL` 环境变量，或修改 `src/main.rs` 中的默认连接字符串。

默认连接: `postgres://water:water123@127.0.0.1:5432/water_tracker`

### 前端 (Node.js)

```bash
cd frontend
npm install
npm run dev    # 开发模式
npm run build  # 生产构建
```

前端已配置代理，`/api/*` 请求会自动转发到 `http://localhost:8080`。

### Docker (可选)

```bash
docker-compose up -d
```

## API

### 认证

```bash
# 登录
POST /api/auth/login
Body: {"username":"admin","password":"admin123"}

# 注册
POST /api/auth/register
Body: {"username":"xxx","password":"xxx"}
```

### 喝水记录

```bash
# 添加喝水记录
POST /api/water/add
Headers: Authorization: Bearer <token>
Body: {"amount_ml": 300}

# 查看今日状态
GET /api/water/status
Headers: Authorization: Bearer <token>

# 查看报表
GET /api/water/report?date=2026-04-21
Headers: Authorization: Bearer <token>

# 周报
GET /api/water/weekly
Headers: Authorization: Bearer <token>
```

## 默认账号

- 用户名: `admin`
- 密码: `admin123`

## 部署

前端构建后运行在 `http://localhost:8029`，通过 nginx 反向代理到 `water.passjava.cn`。

后端运行在 `http://localhost:8080`。
