FROM node:20-alpine as builder

WORKDIR /app

# Copy package files
COPY package.json package-lock.json ./

# Install dependencies
RUN npm install

# Copy source code
COPY . .

# Build the application
RUN npm run build

# Runtime image
FROM node:20-alpine

WORKDIR /app

# Install serve to run the built application
RUN npm install -g serve

# Copy built assets from builder
COPY --from=builder /app/dist dist
COPY --from=builder /app/package.json ./

EXPOSE 5173

CMD ["serve", "-s", "dist", "-l", "5173"]
