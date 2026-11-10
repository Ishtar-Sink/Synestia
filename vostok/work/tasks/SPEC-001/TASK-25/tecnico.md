<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** Feature `apps/web/src/features/settings/`, na `settingsRoute` (`/settings`, aberta pelo menu da conta da TASK-05), em quatro seções: Leitura, Segurança, Seus dados e Administração. Usa só rotas já existentes: `GET /api/v1/account`, `PUT /api/v1/account/session-timeout`, `GET`/`DELETE /api/v1/sessions`, `GET /api/v1/account/export` e `DELETE /api/v1/account` (TASK-06), e `GET /api/v1/admin/backup-status` (TASK-14). A importação é a tela `/import` da TASK-09, aberta por um `CardLink`.

**Decisões:**
- **Tamanho do texto pela troca do token `--font-size-lg`** só dentro de `[data-study-text-scope]` (o corpo do modo foco e a prévia), com `data-study-text` no `html`: A− usa `--font-size-base` (16 px), A mantém 18 px e A+ usa `--font-size-xl` (21 px). O `Prose` `reading` da Vega já usa esse token, então lição, questão, revisão, simulado e redação mudam sem tocar nas features, e a navegação fica igual (ESTUDO-002). Alternativas descartadas: uma prop de tamanho em cada tela (mexeria em seis features) e `zoom` ou `font-size` na raiz (mudaria a navegação). A escolha fica no navegador, como o tema ([project/frontend-06]), porque é preferência do aparelho.
- **Tema pelo `theme.ts` da TASK-05** (`toggleTheme` quando a escolha difere do atual), sem nova função de tema.
- **Bloqueio por inatividade com 5, 15, 30 e 60 minutos**, os valores que a TASK-06 aceita no servidor, que é quem expira a sessão (RF-06). O protótipo mostrava 2, 5 e 15; 2 minutos foi descartado por não existir no servidor.
- **Exportação por link com `download`**, uma requisição `GET` com o cookie de sessão, sem JavaScript e sem guardar o arquivo na memória do app.
- **Exclusão com senha e código do autenticador**, como a TASK-06 exige no `DELETE /api/v1/account`, num `Dialog` com formulário, e não no `ConfirmDialog`, que não tem campos. Depois da exclusão, `queryClient.clear()` e navegação para `/`, onde a guarda da TASK-07 leva ao primeiro acesso.
- **Backup velho decidido pelo servidor** (`is_stale`, RN-17, TASK-14); o cliente só calcula os dias para o texto.
- **`danger` só em "Excluir minha conta"**, a única ação destrutiva da tela (RN-14).

**Riscos.** A troca do token vale para todo texto `--font-size-lg` dentro do corpo do modo foco, inclusive títulos de seção que o usem; as telas de estudo usam o `Prose` `reading` para o texto, então o efeito é o desejado. Os campos exatos do perfil e das sessões são os do `schema.d.ts` gerado da TASK-06.

**Referências da spec.** RF-05, RF-07, RF-08, RF-64, RF-65, RN-01, RN-14, RN-16, RN-17, CT-35, CT-36 (aviso), CA-17; ESTUDO-002, "Ergonomia, leitura e movimento"; [project/privacy-07], [project/security-07].

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts`, alterados também pelas outras tarefas de tela da onda 5 (TASK-15, TASK-16, TASK-19, TASK-21, TASK-22 e TASK-24): o Coordenador as executa em sequência nesses arquivos. `apps/web/src/app/focus-layout.tsx` e `apps/web/src/app/main.tsx` só são alterados por esta tarefa.
