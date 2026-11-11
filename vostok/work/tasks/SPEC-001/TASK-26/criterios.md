### Concluída quando

- [x] O guia de implantação no servidor pessoal descreve configuração, subida, Caddy, resolução do nome, backup, restauração, atualização e diagnóstico, sem nenhum segredo.

  > Como comprovar: abrir `docs/implantacao/servidor-pessoal.md` e ver as onze seções, o bloco `synestia.local { tls internal ... reverse_proxy 127.0.0.1:8080 }` e nenhuma chave ou senha real.

- [x] O Caddy do servidor serve `synestia.local` com `tls internal`, sem afetar o `nebula.local`.

  > Como comprovar: abrir `caddy-validate.txt` e ver `Valid configuration`; a saída do último comando da Verificação continua `200` para o `nebula.local`, como no baseline.

- [x] O Synestia responde em `https://synestia.local` com o certificado da CA interna e os cabeçalhos de segurança.

  > Como comprovar: abrir `synestia-local-healthz.txt` e ver `{"status":"ok","database":"ok"}`; abrir `synestia-local-headers.txt` e ver `strict-transport-security` e `content-security-policy`.

- [x] O app e o banco rodam no servidor pelo `docker-compose.yml`, com o app sem root.

  > Como comprovar: abrir `synestia-containers.txt` e ver `app running`, `db running` e `10001`.

- [x] O computador de uso abre `https://synestia.local` sem aviso de certificado.

  > Como comprovar: abrir `synestia-local-navegador.png` e ver o endereço com o cadeado e a tela do Synestia.
