# ZTIM - Zero-Trust Identity Mesh

A comprehensive **Zero-Trust Identity and Access Management system** built in Rust with a modern React dashboard and multi-language SDKs. This project demonstrates enterprise-grade security patterns with authentication, authorization, and observability.

## 🚀 Features

### 🔐 Authentication & Identity

- **JWT-based authentication** with refresh tokens
- **mTLS (mutual TLS)** for service-to-service authentication
- **Pluggable identity providers** (local DB, OAuth, LDAP ready)
- **Password hashing** with Argon2

### 🛡️ Authorization

- **RBAC (Role-Based Access Control)** with fine-grained permissions
- **ABAC (Attribute-Based Access Control)** with dynamic policies
- **Policy enforcement** via middleware
- **Service-to-service trust** defined via YAML/JSON config

### 🔍 Observability & Security

- **Distributed tracing** with OpenTelemetry + Jaeger
- **Structured audit logging** in JSON format
- **Security event monitoring** (failed logins, policy violations)
- **Real-time dashboard** for monitoring

### 🛠️ Developer Experience

- **REST + gRPC APIs** for external services
- **Multi-language SDKs** (Rust, Go, Node.js)
- **Postman collection** with pre/post-request scripts
- **Docker Compose** for easy local development

### 📊 Admin Dashboard

- **React + Tailwind + shadcn/ui** modern interface
- **User, role, and policy management**
- **Service-to-service trust visualization**
- **Live audit logs & traces**
- **Policy simulator** for testing

## 🏗️ Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   React UI      │    │   REST API      │    │   gRPC API      │
│   Dashboard     │◄──►│   (Axum)        │◄──►│   (Tonic)       │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                │
                                ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Domain        │    │   Infrastructure │    │   Observability │
│   Layer         │◄──►│   Layer          │◄──►│   Layer          │
│                 │    │                 │    │                 │
│ • Auth          │    │ • PostgreSQL    │    │ • OpenTelemetry │
│ • Authorization │    │ • Repositories  │    │ • Jaeger        │
│ • Users         │    │ • Services      │    │ • Audit Logs    │
│ • Policies      │    │ • Middleware    │    │ • Security      │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## 🚀 Quick Start

### Prerequisites

- **Rust** 1.75+ ([Install](https://rustup.rs/))
- **Docker** & **Docker Compose** ([Install](https://docs.docker.com/get-docker/))
- **PostgreSQL** (optional, for local development)

### Option 1: Docker Compose (Recommended)

1. **Clone the repository**

   ```bash
   git clone <repository-url>
   cd zitm-rust
   ```

2. **Start all services**

   ```bash
   make docker-run
   ```

3. **Access the services**
   - **Backend API**: http://localhost:8080
   - **Dashboard**: http://localhost:3000
   - **Jaeger UI**: http://localhost:16686
   - **PostgreSQL**: localhost:5432

### Option 2: Local Development

1. **Setup environment**

   ```bash
   cp env.example .env
   # Edit .env with your configuration
   ```

2. **Setup database** (if using local PostgreSQL)

   ```bash
   make setup-db
   ```

3. **Build and run**
   ```bash
   make build
   make run
   ```

## 📚 API Documentation

### Authentication Endpoints

```bash
# Register a new user
POST /api/auth/register
{
  "email": "user@example.com",
  "username": "user",
  "password": "securepassword",
  "first_name": "John",
  "last_name": "Doe"
}

# Login
POST /api/auth/login
{
  "username": "user",
  "password": "securepassword"
}

# Refresh token
POST /api/auth/refresh
{
  "refresh_token": "your-refresh-token"
}
```

### User Management

```bash
# Get user profile
GET /api/users/profile
Authorization: Bearer <jwt-token>

# Update user
PUT /api/users/{id}
Authorization: Bearer <jwt-token>
{
  "first_name": "Updated Name",
  "attributes": {
    "department": "Engineering"
  }
}
```

### Policy Management

```bash
# Create policy
POST /api/policies
Authorization: Bearer <jwt-token>
{
  "name": "business-hours-access",
  "resource": "order-service",
  "action": "create",
  "conditions": [
    {
      "attribute": "time",
      "operator": "in",
      "value": [9, 10, 11, 12, 13, 14, 15, 16, 17]
    }
  ],
  "effect": "Allow"
}
```

## 🔧 Configuration

### Environment Variables

```bash
# Database
DATABASE__URL=postgresql://user:password@localhost:5432/zitm_db
DATABASE__MAX_CONNECTIONS=10

# Security
SECURITY__JWT_SECRET=your-super-secret-jwt-key
SECURITY__JWT_EXPIRATION_HOURS=24

# Server
SERVER__HOST=127.0.0.1
SERVER__PORT=8080

# Observability
OBSERVABILITY__LOG_LEVEL=info
OBSERVABILITY__JAEGER_ENDPOINT=http://localhost:14268/api/traces
```

### Trust Mesh Configuration

```yaml
trust_mesh:
  services:
    api_gateway:
      name: "api-gateway"
      endpoint: "http://localhost:8081"
      allowed_services:
        - "user-service"
        - "order-service"
      attributes:
        environment: "production"
        version: "1.0.0"

  policies:
    - name: "business-hours-access"
      resource: "order-service"
      action: "create"
      conditions:
        - attribute: "time"
          operator: "in"
          value: [9, 10, 11, 12, 13, 14, 15, 16, 17]
      effect: "Allow"
```

## 🧪 Testing

### Run Tests

```bash
make test
```

### Integration Tests

```bash
# Start test environment
docker-compose -f docker-compose.test.yml up -d

# Run integration tests
cargo test --test integration

# Cleanup
docker-compose -f docker-compose.test.yml down
```

### Load Testing

```bash
# Install wrk
cargo install wrk

# Run load test
wrk -t12 -c400 -d30s http://localhost:8080/health
```

## 📊 Monitoring & Observability

### Metrics

- **Request rate**: Requests per second
- **Response time**: P50, P95, P99 latencies
- **Error rate**: 4xx, 5xx error percentages
- **Authentication success/failure rates**

### Traces

- **Distributed tracing** across services
- **Request flow visualization** in Jaeger
- **Performance bottleneck identification**

### Logs

- **Structured JSON logs** for easy parsing
- **Audit trail** for compliance
- **Security event logging**

## 🔒 Security Features

### Authentication

- **JWT tokens** with configurable expiration
- **Refresh token rotation**
- **Password hashing** with Argon2
- **Rate limiting** on auth endpoints

### Authorization

- **Role-based access control (RBAC)**
- **Attribute-based access control (ABAC)**
- **Policy evaluation** with multiple conditions
- **Service-to-service authentication**

### Data Protection

- **Encrypted data at rest** (database)
- **TLS encryption** in transit
- **Secure headers** (HSTS, CSP, etc.)
- **Input validation** and sanitization

## 🚀 Deployment

### Production Checklist

- [ ] Change default JWT secret
- [ ] Configure production database
- [ ] Set up SSL/TLS certificates
- [ ] Configure monitoring and alerting
- [ ] Set up backup strategy
- [ ] Configure rate limiting
- [ ] Set up CI/CD pipeline

### Kubernetes Deployment

```bash
# Apply Kubernetes manifests
kubectl apply -f k8s/

# Check deployment status
kubectl get pods -n zitm
kubectl get services -n zitm
```

## 🤝 Contributing

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/amazing-feature`
3. **Commit your changes**: `git commit -m 'Add amazing feature'`
4. **Push to the branch**: `git push origin feature/amazing-feature`
5. **Open a Pull Request**

### Development Guidelines

- Follow **Rust coding standards**
- Write **comprehensive tests**
- Update **documentation**
- Follow **conventional commits**

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- **Axum** for the web framework
- **SQLx** for database operations
- **Tonic** for gRPC support
- **OpenTelemetry** for observability
- **React** and **Tailwind** for the UI

## 📞 Support

- **Issues**: [GitHub Issues](https://github.com/your-org/zitm-rust/issues)
- **Discussions**: [GitHub Discussions](https://github.com/your-org/zitm-rust/discussions)
- **Documentation**: [Wiki](https://github.com/your-org/zitm-rust/wiki)

---

**Built with ❤️ by the ZTIM Team**
