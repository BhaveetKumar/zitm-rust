# ZTIM Dashboard

A modern, responsive admin dashboard for the Zero-Trust Identity Mesh (ZTIM) system built with Next.js, Tailwind CSS, and shadcn/ui.

## Features

- 🔐 **Authentication**: Secure login with JWT tokens
- 📊 **Dashboard Overview**: Real-time statistics and metrics
- 👥 **User Management**: View and manage system users
- 🔧 **Service Management**: Monitor and configure services
- 🛡️ **Policy Management**: Security policy configuration
- 📝 **Audit Logs**: Comprehensive activity tracking
- 🚨 **Security Events**: Real-time security monitoring
- 📈 **Analytics**: Interactive charts and reports
- 🌙 **Dark Mode**: Built-in dark/light theme support

## Tech Stack

- **Framework**: Next.js 15 with App Router
- **Styling**: Tailwind CSS
- **UI Components**: shadcn/ui
- **Charts**: Recharts
- **Icons**: Lucide React
- **HTTP Client**: Axios
- **Form Handling**: React Hook Form + Zod

## Getting Started

### Prerequisites

- Node.js 18+
- npm or yarn
- ZTIM Backend running on `http://localhost:8080`

### Installation

1. Install dependencies:

```bash
npm install
```

2. Start the development server:

```bash
npm run dev
```

3. Open [http://localhost:3000](http://localhost:3000) in your browser.

### Building for Production

```bash
npm run build
npm start
```

## Docker Deployment

The dashboard can be deployed using Docker:

```bash
# Build the image
docker build -t zitm-dashboard .

# Run the container
docker run -p 3000:3000 zitm-dashboard
```

Or use Docker Compose with the full ZTIM stack:

```bash
docker-compose up zitm-dashboard
```

## API Integration

The dashboard connects to the ZTIM backend API at `http://localhost:8080`. Make sure the backend is running before accessing the dashboard.

### Environment Variables

- `NEXT_PUBLIC_API_URL`: Backend API URL (default: `http://localhost:8080`)

## Project Structure

```
src/
├── app/                 # Next.js App Router
│   ├── layout.tsx      # Root layout
│   └── page.tsx        # Main dashboard page
├── components/         # React components
│   ├── ui/            # shadcn/ui components
│   ├── login-form.tsx # Authentication form
│   ├── sidebar.tsx    # Navigation sidebar
│   └── dashboard-content.tsx # Main dashboard content
└── lib/               # Utility functions
    └── utils.ts       # Tailwind CSS utilities
```

## Development

### Adding New Components

1. Use shadcn/ui CLI to add new components:

```bash
npx shadcn@latest add [component-name]
```

2. Create custom components in `src/components/`

### Styling

- Use Tailwind CSS classes for styling
- Follow the design system defined in `src/app/globals.css`
- Use shadcn/ui components for consistency

### State Management

- Use React hooks for local state
- Consider Context API for global state if needed
- Keep components focused and composable

## Contributing

1. Follow the existing code style and patterns
2. Use TypeScript for type safety
3. Write meaningful component and function names
4. Add proper error handling and loading states
5. Test your changes thoroughly

## License

This project is part of the ZTIM (Zero-Trust Identity Mesh) system.
