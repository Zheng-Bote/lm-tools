#!/bin/sh
# Ersatz für md-mcp: antwortet mit festen Daten, das Buch kommt in zwei Seiten.
if [ "$2" = "/fehlt" ]; then
    echo "md-mcp: kein Index vorhanden" >&2
    exit 1
fi
reply() {
    printf '{"jsonrpc":"2.0","method":"notifications/message","params":{}}\n'
    printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$id" "$1"
}
# Prüft auf alle Teile, unabhängig von der Reihenfolge der JSON-Felder.
has() {
    for part in "$@"; do
        case "$line" in *"$part"*) ;; *) return 1 ;; esac
    done
}
while IFS= read -r line; do
    id=$(printf '%s' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
    if has '"initialize"'; then
        reply '{"protocolVersion":"2025-06-18"}'
    elif has notifications/initialized; then
        :
    elif has '"query":"haengt"'; then
        sleep 5
    elif has '"query":"C++"'; then
        reply '{"isError":true,"content":[{"type":"text","text":"fts5: syntax error"}]}'
    elif has '"query":"nichts"'; then
        reply '{"structuredContent":{"query":"nichts","total":0,"results":[]}}'
    elif has '"query":"kein-json"'; then
        echo "kein JSON"
    elif has '"query":"leer"'; then
        reply '{}'
    elif has '"query":"schleife"'; then
        reply '{"structuredContent":{"results":[{"path":"/v/Schleife.md"}]}}'
    elif has vault_document /v/Schleife.md; then
        reply '{"structuredContent":{"content":"x","truncated":true,"next_offset":0}}'
    elif has vault_search; then
        reply '{"structuredContent":{"results":[{"path":"/v/Buch.md","title":"Buch","snippet":"...das <b>zweite</b> Fazit steht dort..."},{"path":"/v/Notiz.md","title":"Notiz","snippet":"eine kurze <b>Notiz</b>"}]}}'
    elif has vault_retrieve '"scope_paths":["docs/**"]' '"scope_tags":["ddd"]'; then
        reply '{"structuredContent":{"sources":[{"path":"/v/Buch.md"},{"path":"/v/Buch.md","section":"Zwei","snippet":"Text zwei"},{"path":"/v/Buch.md","section":"Summary","snippet":"das zweite Fazit"}]}}'
    elif has vault_document /v/Buch.md '"offset":0'; then
        reply '{"structuredContent":{"content":"# Buch\n\n## Eins\n\n### Summary\n\nDas erste Fazit\n\n## Zw","truncated":true,"next_offset":50}}'
    elif has vault_document /v/Buch.md '"offset":50'; then
        reply '{"structuredContent":{"content":"ei\n\nText zwei\n\n### Summary\n\nDas zweite Fazit steht dort\n","truncated":false}}'
    elif has vault_document /v/Notiz.md; then
        reply '{"structuredContent":{"content":"Nur eine kurze Notiz\n","truncated":false}}'
    else
        printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-1,"message":"unerwartet"}}\n' "$id"
    fi
done
