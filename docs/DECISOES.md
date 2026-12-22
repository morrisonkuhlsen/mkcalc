# Decisões

Registre aqui o que foi decidido e por quê, uma linha por decisão, a mais nova em cima.

- "Rust puro" quer dizer: `nucleo` sem nenhuma dependência; `app` só com `eframe`. Uma crate nova no `app` precisa do sim do Dante.
- Gráficos desenhados com o pintor do `egui`, sem `egui_plot`: são quatro formas simples e uma dependência a menos.
- Os argumentos do harness são `f64`, no mesmo formato para todos os modos, para o teste não depender da interface.
- Testes esperam erro relativo, para que caudas pequenas contem tanto quanto valores grandes.
- Nome do programa em aberto. `nucleo` e `app` são nomes internos.
