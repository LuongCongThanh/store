# Storefront (Next.js). Next chuyển /api/v1 sang backend qua rewrites,
# nên trình duyệt chỉ gọi cùng origin. API_ORIGIN và URL công khai được ghi vào bản build.
FROM node:24-alpine AS build
WORKDIR /app
RUN corepack enable
COPY package.json pnpm-lock.yaml ./
COPY pnpm-workspace.yaml* .npmrc* ./
RUN HUSKY=0 pnpm install --frozen-lockfile
COPY . .
ARG SITE_URL
ENV NODE_ENV=production \
    NEXT_TELEMETRY_DISABLED=1 \
    NEXT_PUBLIC_SITE_URL=${SITE_URL} \
    API_ORIGIN=http://backend:8080 \
    NEXT_PUBLIC_API_MOCKING=false \
    IMAGE_STORAGE_HOST=res.cloudinary.com
RUN pnpm build

FROM node:24-alpine
WORKDIR /app
RUN corepack enable
ARG SITE_URL
ENV NODE_ENV=production \
    NEXT_TELEMETRY_DISABLED=1 \
    NEXT_PUBLIC_SITE_URL=${SITE_URL} \
    API_ORIGIN=http://backend:8080 \
    NEXT_PUBLIC_API_MOCKING=false \
    IMAGE_STORAGE_HOST=res.cloudinary.com \
    PORT=3000
COPY --from=build /app ./
EXPOSE 3000
CMD ["pnpm", "start", "-p", "3000", "-H", "0.0.0.0"]
