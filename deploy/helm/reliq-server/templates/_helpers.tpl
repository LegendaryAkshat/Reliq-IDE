{{- define "reliq-server.name" -}}
reliq-server
{{- end }}

{{- define "reliq-server.fullname" -}}
{{- printf "%s-%s" .Release.Name (include "reliq-server.name" .) | trunc 63 | trimSuffix "-" }}
{{- end }}
