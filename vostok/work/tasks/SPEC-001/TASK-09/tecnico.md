<!-- Escrito no planejamento com o que a tarefa vai fazer e enriquecido na conclusão com o que foi feito. -->

**Abordagem.** A feature `apps/web/src/features/content-import/` entrega a tela `/import`, dentro do shell: `PackagePicker` (escolha do `.zip`), `ImportProgress` (etapas e barra), `ImportReport` (resumo ou lista de erros) e `ImportScreen`, que liga tudo pela máquina de estados de `usePackageImport` (`idle`, `uploading`, `processing`, `imported`, `rejected`, `failed`). O servidor (TASK-08) valida e grava numa única requisição, então as etapas visíveis são duas: o envio, com a porcentagem real dos bytes, e a validação com gravação, em barra indeterminada (RF-12, [project/frontend-04]). O resultado segue o protótipo (`viewBoasVindas`, passo 3) e o microtexto do ESTUDO-002 ("O pacote tem 3 problemas. Nada foi importado.").

**Decisões:**
- **Envio por `XMLHttpRequest`**, e não pelo `openapi-fetch`: o `fetch` não informa o progresso do envio, e o pacote com mídia pode ter dezenas de MB. O tipo da resposta continua vindo de `schema.d.ts`, e o CSRF sai de `csrfHeaders()`, extraído do cliente da TASK-05 para não duplicar a regra.
- **Duas etapas honestas**, e não três (validar e gravar separados): a API devolve só o fim; inventar uma terceira etapa seria um progresso que não corresponde ao servidor. Uma rota de acompanhamento por etapa fica fora desta spec.
- **Motivo traduzido por código** (`reasons.<code>` com parâmetros), com a mensagem genérica `reasons.unknown` mostrando o código quando falta tradução ([project/language-08]). A lista mostra os 100 primeiros erros e conta o resto, para um pacote muito quebrado não travar a tela; o CB-03 (um item inválido entre centenas) mostra só aquele item.
- **Recusa em `Callout` neutro com ícone de alerta**, e só a falha de sistema em `ErrorState` (RN-14). O duplicado (CB-05) e o limite de tamanho têm textos próprios.
- **Foco no título do resultado** ao terminar, para o leitor de tela anunciar o desfecho, além da região `aria-live="polite"` das etapas (RNF-01).
- **Sucesso invalida as queries** do `QueryClient`, para Estudar e Hoje mostrarem o conteúdo novo sem recarregar.
- **Sem arrastar e soltar** nesta fase: o uso é pelo computador, com o seletor de arquivos do sistema; fica como melhoria futura.

**Riscos.** O nome do campo do multipart, a forma da lista de erros e os códigos de motivo dependem da TASK-08; o passo 3 cria uma tradução para cada código encontrado no domínio dela, e as fixtures com `satisfies` acusam no typecheck qualquer diferença de formato.

**Referências da spec.** RF-11, RF-12 (com RF-10 e CB-03 a CB-05 no servidor, TASK-08), FA-02, RN-03, RN-14, "Contratos e interfaces" (`POST /api/v1/content-packages`), CA-04.

**Arquivos em comum com a onda.** `apps/web/src/app/routes.tsx`, `apps/web/src/i18n/pt-br/index.ts` e `apps/web/src/app/api/schema.d.ts` também são alterados pela TASK-07 e pela TASK-17, na mesma onda 4: o Coordenador sequencia as edições, e o `gen:api` roda de novo depois da última tarefa de servidor da onda. `apps/web/src/app/api/client.ts` só é alterado por esta tarefa na onda.
