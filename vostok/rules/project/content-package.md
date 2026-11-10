# Pacote de conteúdo

Define o formato aberto e versionado usado para importar, compartilhar e exportar conteúdo no Synestia.

[project/content-package-01]: O pacote é um `.zip` com um manifesto, o conteúdo em JSON ou YAML com texto em Markdown e a mídia junto.
[project/content-package-02]: O schema do pacote é versionado e publicado no repositório; o mesmo schema valida a importação e guia as skills de IA.
[project/content-package-03]: Na importação, o pacote inteiro é validado antes de qualquer gravação; um item inválido recusa o pacote com a lista do que está errado.
[project/content-package-04]: Pacotes exportados levam só o conteúdo, nunca a marca da instância.
[project/content-package-05]: O software e o repositório não distribuem nenhum banco de questões embutido.
[project/content-package-06]: O mesmo formato serve para importar o que uma IA gerou, compartilhar entre instâncias e levar os dados embora.
