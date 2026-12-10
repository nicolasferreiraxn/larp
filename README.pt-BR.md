[English](README.md) · **Português**

# LarpCity v1.3.0 com teclado e mouse nativos

Não é build oficial da LarpCity ([oficial aqui](https://github.com/larpcity/larp/releases)). Teclado e mouse entram no sistema de controles do próprio jogo, como no RDR2 de PC, sem pad virtual. Build do jogo: 1.0.2.1.

**Feito com a ajuda de Tang** ([Tang000010](https://github.com/Tang000010), han987980@gmail.com): revisou o nosso código de teclas, achou bugs reais e nos deu a árvore de contextos de entrada que a regra do Esc e a checagem de conflitos usam. Obrigado, Tang!

## Instalar
1. Instale a [LarpCity v1.3.0 oficial](https://github.com/larpcity/larp/releases/tag/v1.3.0) (FULL) como o README dela manda.
2. Renomeie o `Larp\bin\larp.exe` oficial para `larp-official.exe` (para poder voltar).
3. Baixe o zip dos [Releases](https://github.com/nicolasferreiraxn/larp/releases) e extraia na pasta que **contém** a `Larp`.
4. Abra `series-x.cmd` / `series-s.cmd` como sempre. Não precisa de `.bat`.

## Usar
- Clique dentro do jogo para prender o mouse (Alt+Tab solta).
- Trocar teclas: Pausa → **Ajustes → Controles → "Mouse e teclado"**. Enter/clique troca, ←/→ escolhe a tecla 1 ou 2, Delete apaga, Backspace volta o padrão.
- **144 fps:** copie `nossa.example.ini` para `nossa.ini` e tire o `;` de `LARP_FRAME_RATE = 144`.
- Problema? Rode `Larp\bin\larp.exe zip-logs` e abra uma issue aqui com o zip.

## O que funciona
- Testado no jogo: teclado e mouse nativos sem configurar nada, página de teclas em duas colunas, câmera pelo mouse, ponteiro nos menus, avisos com teclas de PC, 144 fps, mouse preso mesmo com um controle com drift ligado.
- Corrigido, a confirmar no jogo: mira com o mouse no fliperama de zumbis (segure o botão esquerdo), ícone WASD na ligação direta, Esc no chuveiro e com notificação, O para soltar o barco, C para focar no carro.
- Desempenho igual ao da v1.3.0 oficial (estamos medindo comando a comando para melhorar). A aba Gráficos vem desligada.

Sem arquivos do jogo: a linha da página de teclas e os textos em outros idiomas são lidos do seu jogo em tempo de execução. Licença GPL-3.0-or-later, como o upstream.
