# TASK-26: Implantação no servidor pessoal

Arquivo gerado pelo vostok a cada mudança de estado; não edite.

- **Spec:** SPEC-001
- **Status:** validating
- **Onda:** 3
- **Dependências:** TASK-04

## Arquivos

- [Execução](execucao.md): o que ler, mudar e os passos.
- [Verificação](verificacao.md): baseline, comandos e evidências.
- [Critérios](criterios.md): quando a tarefa está concluída.
- [Resumo executivo](executivo.md)
- [Detalhes técnicos](tecnico.md)
- [Registro](registro.md): etapas da execução e histórico de ajustes.

## Card

- **Título:** Implantação no servidor pessoal
- **Tipo:** tarefa
- **Descrição:** Guia de implantação com o Caddy em `synestia.local` e `tls internal`, e a subida no servidor.
- **Critérios de aceite:**
  - [ ] O guia de implantação no servidor pessoal descreve configuração, subida, Caddy, resolução do nome, backup, restauração, atualização e diagnóstico, sem nenhum segredo.
  - [ ] O Caddy do servidor serve `synestia.local` com `tls internal`, sem afetar o `nebula.local`.
  - [ ] O Synestia responde em `https://synestia.local` com o certificado da CA interna e os cabeçalhos de segurança.
  - [ ] O app e o banco rodam no servidor pelo `docker-compose.yml`, com o app sem root.
  - [ ] O computador de uso abre `https://synestia.local` sem aviso de certificado.
- **Rótulos:** SPEC-001, padrao
- **Estimativa:** padrao
- **Bloqueada por:** TASK-04
