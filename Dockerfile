# Web-Fassung: nur statische Dateien. Das Bündel in dist/ baut vorher Trunk
# (siehe README und .gitea/workflows/pruefen.yml), die nginx-Konfiguration
# mit der Prüfsumme des Startskripts erzeugt scripts/nginx-conf.py.
FROM nginx:1-alpine
LABEL app=ipa-editor
COPY deploy/default.conf /etc/nginx/conf.d/default.conf
COPY dist /usr/share/nginx/html
HEALTHCHECK --interval=30s --timeout=3s --start-period=3s --retries=3 \
  CMD wget -q -O /dev/null http://127.0.0.1/ || exit 1
