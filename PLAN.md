# Plano de Desenvolvimento: Janelas (Rust i3 Clone)

Este plano define as etapas para a construção de um Window Manager (WM) X11 inspirado no i3, focado em simplicidade, legibilidade e robustez (Rust).

## Etapa 1: Fundação (Conexão e Event Loop)
- **Objetivo:** Estabelecer o processo como o único WM rodando e processar a fila de eventos do X11.
- **Tarefas:**
  - Registrar eventos na root window (`SubstructureRedirect`, `SubstructureNotify`).
  - Lidar com falhas de registro (outro WM já rodando).
  - Implementar o loop de eventos bloqueante (`conn.wait_for_event()`).
  - Lidar com eventos básicos do ciclo de vida da janela: `MapRequest`, `UnmapNotify`, `DestroyNotify`.

## Etapa 2: Estrutura de Dados (A Árvore Tiling)
- **Objetivo:** Implementar o modelo mental do i3 (Tree).
- **Tarefas:**
  - Criar estruturas: `Tree`, `Workspace`, `Container`, `Window`.
  - Implementar relacionamentos pai-filho.
  - Lógica para adicionar e remover nós da árvore.

## Etapa 3: Lógica de Tiling e Layout
- **Objetivo:** Posicionar as janelas na tela dividindo o espaço.
- **Tarefas:**
  - Algoritmo de renderização: percorrer a árvore calculando retângulos (x, y, width, height).
  - Aplicar as coordenadas via `ConfigureWindow`.
  - Lidar com divisões Horizontal e Vertical.

## Etapa 4: Foco e Input (Teclado/Mouse)
- **Objetivo:** Navegação e atalhos.
- **Tarefas:**
  - Gerenciar qual nó da árvore tem o foco.
  - Mudar bordas/cores da janela focada.
  - Registrar `GrabKey` na root window para atalhos do WM.
  - Comandos básicos via teclado (fechar janela, mudar foco, split).

## Etapa 5: Configuração e IPC (Opcional para MVP, Essencial para i3)
- **Objetivo:** Customização sem recompilar.
- **Tarefas:**
  - Parser simples (ou usar crate `toml`/`serde`) para atalhos e cores.
  - Socket local para IPC (i3-msg clone).

## Etapa 6: Testes Extensivos e Edge Cases
- **Objetivo:** Garantir estabilidade total.
- **Tarefas:**
  - **Testes Unitários:** Operações na `Tree` (adicionar, remover, splits aninhados bizarros).
  - **Edge Cases da Árvore:** Remoção do último nó, ciclo de focos.
  - **Testes de Integração X11:** Usar Xephyr (X server aninhado) para simular mapeamento rápido de 100 janelas (stress test), fechamento abrupto de clientes, e race conditions de `DestroyNotify`.

---
*Status: Executando Etapa 1.*