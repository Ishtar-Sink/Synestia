# Frontend

Define a interface do Synestia conforme a identidade do Ishtar Sink, com celular primeiro e funcionamento offline.

[project/frontend-01]: Celular primeiro: layout funcional a partir de 360 px, com pontos de quebra em 720 px e 480 px.
[project/frontend-02]: Leve em dados: orçamento de peso por tela medido, imagens comprimidas e nenhum vídeo embutido por padrão.
[project/frontend-03]: Lazy loading sempre que possível: rotas, namespaces de tradução, imagens e mídia carregados sob demanda.
[project/frontend-04]: Toda espera tem feedback visível: skeleton no carregamento, barra de progresso em importação, download para uso offline e sincronização, e o estado da operação sempre dito ao usuário (ex.: offline, sincronizando 3 de 10, sincronizado).
[project/frontend-05]: PWA instalável, com o manifesto (nome e ícone) gerado por instância.
[project/frontend-06]: Tema claro como padrão (`<html data-theme="light">`) e alternância salva no navegador; sem escolha salva, vale o `prefers-color-scheme`.
[project/frontend-07]: Contraste WCAG AA; `textFaint` nunca é texto de leitura; o fundo de um estado é sempre o token `*Soft` correspondente.
[project/frontend-08]: Animações só com tokens de movimento, até 320 ms, respeitando `prefers-reduced-motion`.
[project/frontend-09]: White label troca só a camada de marca, por variáveis CSS; uma cor de marca sem 4,5:1 sobre `bg` e `surface` é recusada para texto no backoffice, com o motivo.
[project/frontend-10]: O link para o código-fonte da versão em uso não pode ser removido; o crédito "feito com Synestia" vem ligado por padrão.
[project/frontend-11]: Tudo navegável por teclado, com foco visível e HTML semântico; datas e números formatados com `Intl`, no locale do usuário.
[project/frontend-12]: Toda tela mostra os estados vazio (com texto explicativo), carregando, erro e offline.
