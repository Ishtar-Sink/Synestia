# Estilo de código

Define as regras de escrita e qualidade do código TypeScript e Rust do Synestia.

[project/code-style-01]: TypeScript sem `any` e sem `@ts-ignore`; ESLint e Prettier sem nenhum warning.
[project/code-style-02]: Rust passa limpo em `cargo fmt` e em `cargo clippy -- -D warnings`.
[project/code-style-03]: Rust sem `unwrap`, `expect` ou `panic!` fora dos testes; erros tipados com `thiserror`, convertidos em resposta HTTP só na camada `interface`.
[project/code-style-04]: `#![forbid(unsafe_code)]` em todos os crates.
[project/code-style-05]: Datas e horas guardadas em UTC; o dia de estudo, a missão do dia e a data-alvo são calculados no fuso do usuário.
[project/code-style-06]: Estilos só com tokens do tema da Vega: nenhuma cor, raio, espaço ou duração literal.
[project/code-style-07]: Nomes semânticos que dizem o que o arquivo ou a função faz; nada de `utils`, `helpers` ou `common` genéricos.
[project/code-style-08]: Sem código morto ou comentado; um `TODO` só existe com o ID da spec ou da tarefa.
[project/code-style-09]: Comentários explicam o porquê, não o quê.
[project/code-style-10]: Nenhum arquivo de código passa de 200 linhas; acima disso, o módulo é dividido por responsabilidade.
[project/code-style-11]: Clean code: nomes que revelam a intenção, funções curtas com uma única responsabilidade e um nível de abstração, retorno antecipado, sem duplicação e sem efeito colateral escondido.
