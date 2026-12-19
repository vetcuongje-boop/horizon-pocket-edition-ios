FROM node:22-bookworm-slim
WORKDIR /app
COPY package*.json ./
RUN npm ci --omit=dev && mkdir /data && chown node:node /data
COPY slash.js community.js dashboard.js core.js commands.js bot.js ./
COPY profile.js luros-avatar.png luros-banner.png ./
USER node
ENV DB_PATH=/data/memory.sqlite
CMD ["node", "bot.js"]
