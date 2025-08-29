# ZTIM - Zero-Trust Identity Mesh

A comprehensive Zero-Trust Identity Mesh (ZTIM) system built with Rust backend and React/Next.js frontend, providing enterprise-grade authentication, authorization, and observability.

## 🏗️ Architecture

ZTIM follows a clean architecture pattern with clear separation of concerns:

```
┌─────────────────────────────────────────────────────────────┐
│                    Presentation Layer                       │
├─────────────────────────────────────────────────────────────┤
│  React Dashboard (Next.js)  │  REST API (Axum)  │  gRPC API │
├─────────────────────────────────────────────────────────────┤
│                    Application Layer                        │
├─────────────────────────────────────────────────────────────┤
│  Auth Service  │  Authorization Service  │  Audit Service   │
├─────────────────────────────────────────────────────────────┤
│                    Domain Layer                             │
├─────────────────────────────────────────────────────────────┤
│  Users  │  Policies  │  Services  │  Audit Logs  │  Events  │
├─────────────────────────────────────────────────────────────┤
│                  Infrastructure Layer                       │
├─────────────────────────────────────────────────────────────┤
│  PostgreSQL  │  Jaeger  │  External Services  │  Identity   │
└─────────────────────────────────────────────────────────────┘
```

## 🚀 Features

### 🔐 Authentication & Authorization
- **JWT-based Authentication** with refresh tokens
- **Role-Based Access Control (RBAC)** and **Attribute-Based Access Control (ABAC)**
- **Multi-Factor Authentication (MFA)** support
- **Service-to-Service Authentication** with mTLS
- **Fine-grained Policy Management** with YAML/JSON configuration

### 🛡️ Security
- **Zero-Trust Architecture** - never trust, always verify
- **Argon2 Password Hashing** for secure credential storage
- **Structured Audit Logging** for compliance and monitoring
- **Security Event Detection** and alerting
- **Trust Policy Enforcement** for service communication

### 📊 Observability
- **OpenTelemetry Integration** for distributed tracing
- **Jaeger Tracing** for request flow visualization
- **Structured JSON Logging** with correlation IDs
- **Real-time Dashboard** with metrics and analytics
- **Security Event Monitoring** and alerting

### 🎨 Modern UI Dashboard
- **React 18** with **Next.js 15** App Router
- **Tailwind CSS** for responsive design
- **shadcn/ui** component library
- **Recharts** for interactive data visualization
- **Dark/Light Mode** support
- **Real-time Updates** and notifications

## 🛠️ Tech Stack

### Backend (Rust)
- **Framework**: Axum (REST API), Tonic (gRPC)
- **Database**: PostgreSQL with SQLx ORM
- **Authentication**: JWT, Argon2
- **Observability**: OpenTelemetry, Jaeger
- **Configuration**: YAML/JSON with environment overrides
- **Testing**: Mock repositories for development

### Frontend (Next.js)
- **Framework**: Next.js 15 with App Router
- **Styling**: Tailwind CSS
- **Components**: shadcn/ui
- **Charts**: Recharts
- **HTTP Client**: Axios
- **State Management**: React Hooks

### Infrastructure
- **Containerization**: Docker & Docker Compose
- **Database**: PostgreSQL 15
- **Tracing**: Jaeger
- **CI/CD**: GitHub Actions ready

## 📦 Quick Start

### Prerequisites
- **Rust** 1.70+
- **Node.js** 18+
- **Docker** & **Docker Compose**
- **PostgreSQL** (optional, can run without database)

### Option 1: Docker Compose (Recommended)

```bash
# Clone the repository
git clone <repository-url>
cd zitm-rust

# Start all services
docker-compose up -d

# Access the services
# Dashboard: http://localhost:3000
# Backend API: http://localhost:8080
# Jaeger: http://localhost:16686
```

### Option 2: Development Mode

```bash
# Backend
cargo run

# Frontend (in another terminal)
cd zitm-dashboard
npm install
npm run dev
```

### Option 3: Production Build

```bash
# Build and run backend
cargo build --release
./target/release/zitm-backend

# Build and run frontend
cd zitm-dashboard
npm run build
npm start
```

## 🔧 Configuration

### Environment Variables

Create a `.env` file based on `env.example`:

```bash
# Database
DATABASE_URL=postgresql://user:password@localhost:5432/zitm

# Security
JWT_SECRET=your-super-secret-jwt-key-change-in-production
JWT_EXPIRATION_HOURS=24
REFRESH_TOKEN_EXPIRATION_DAYS=30

# Server
SERVER_PORT=8080

# Observability
LOG_LEVEL=info
JAEGER_ENDPOINT=http://localhost:14268/api/traces
```

### Trust Policies

Configure service-to-service trust policies in `config/default.yaml`:

```yaml
trust_mesh:
  services:
    api-gateway:
      allowed_services: ["user-service", "payment-service"]
      environment: "production"
    
    user-service:
      allowed_services: ["database"]
      environment: "production"
  
  policies:
    - name: "strict-production"
      effect: "allow"
      conditions:
        environment: "production"
        time_window: "business-hours"
```

## 📚 API Documentation

### Authentication Endpoints

```bash
# Login
POST /api/auth/login
{
  "username": "user",
  "password": "password"
}

# Register
POST /api/auth/register
{
  "email": "user@example.com",
  "username": "user",
  "password": "password",
  "first_name": "John",
  "last_name": "Doe"
}

# Refresh Token
POST /api/auth/refresh
{
  "refresh_token": "token"
}

# Logout
POST /api/auth/logout
```

### Health Check

```bash
GET /health
# Returns: "OK"
```

## 🧪 Testing

### Backend Tests

```bash
# Run all tests
cargo test

# Run with coverage
cargo tarpaulin

# Run integration tests
cargo test --test integration
```

### Frontend Tests

```bash
cd zitm-dashboard

# Run tests
npm test

# Run with coverage
npm run test:coverage

# Run E2E tests
npm run test:e2e
```

## 📊 Dashboard Features

### Authentication
- Secure login with JWT tokens
- User session management
- Role-based access control

### Dashboard Overview
- Real-time system statistics
- Authentication activity charts
- Security event monitoring
- Recent activity feed

### User Management
- User creation and management
- Role assignment
- Permission management
- User activity tracking

### Service Management
- Service registration
- Trust policy configuration
- Service health monitoring
- Certificate management

### Policy Management
- RBAC/ABAC policy creation
- Policy evaluation
- Policy testing and validation
- Policy versioning

### Audit & Security
- Comprehensive audit logs
- Security event detection
- Compliance reporting
- Real-time alerts

## 🔒 Security Features

### Zero-Trust Principles
- **Never Trust, Always Verify**: Every request is authenticated and authorized
- **Least Privilege Access**: Users and services get minimal required permissions
- **Continuous Monitoring**: All activities are logged and monitored
- **Micro-segmentation**: Fine-grained access control between services

### Security Measures
- **Encryption at Rest**: All sensitive data is encrypted
- **Encryption in Transit**: TLS/SSL for all communications
- **Secure Headers**: Security headers for web applications
- **Input Validation**: Comprehensive input sanitization
- **Rate Limiting**: Protection against brute force attacks

## 🚀 Deployment

### Docker Deployment

```bash
# Build images
docker-compose build

# Deploy to production
docker-compose -f docker-compose.prod.yml up -d
```

### Kubernetes Deployment

```bash
# Apply Kubernetes manifests
kubectl apply -f k8s/

# Check deployment status
kubectl get pods -n zitm
```

### Cloud Deployment

The application is designed to be cloud-native and can be deployed to:
- **AWS** (ECS, EKS)
- **Google Cloud** (GKE, Cloud Run)
- **Azure** (AKS, Container Instances)
- **DigitalOcean** (Kubernetes)

## 📈 Monitoring & Observability

### Metrics
- Authentication success/failure rates
- API response times
- Database connection health
- Security event frequency

### Logging
- Structured JSON logs
- Correlation IDs for request tracing
- Log levels (DEBUG, INFO, WARN, ERROR)
- Centralized log aggregation

### Tracing
- Distributed request tracing
- Service dependency mapping
- Performance bottleneck identification
- Error propagation tracking

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Development Guidelines
- Follow Rust coding standards
- Write comprehensive tests
- Update documentation
- Use conventional commit messages
- Ensure all CI checks pass

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🆘 Support

- **Documentation**: [Wiki](link-to-wiki)
- **Issues**: [GitHub Issues](link-to-issues)
- **Discussions**: [GitHub Discussions](link-to-discussions)
- **Email**: support@ztim.example.com

## 🙏 Acknowledgments

- **Rust Community** for the excellent ecosystem
- **Next.js Team** for the amazing React framework
- **shadcn/ui** for the beautiful component library
- **OpenTelemetry** for observability standards

---

**ZTIM** - Building secure, scalable, and observable identity systems for the modern world. 🔐✨
