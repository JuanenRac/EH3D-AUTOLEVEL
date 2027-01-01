<!-- =============================================================================
EH3D-AUTOLEVEL
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-AUTOLEVEL banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-AUTOLEVEL
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### Corrige o Z de um programa G-code com o mapa de alturas da mesa

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.6-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma biblioteca Rust e um programa de linha de comandos (`eh3d-autolevel`) com 381 testes que correm num computador: corrige o Z de um programa G-code com o mapa de alturas da mesa, partindo os movimentos em pedaços que seguem a superfície. Tem uma janela (compilada com `--features gui`) que abre um programa G-code e um mapa de alturas, mostra a mesa como uma malha colorida com as trajetórias niveladas por cima e exporta, a janela só foi vista na imagem deste README; não foi experimentado numa máquina e não foi verificado com uma coleção de ficheiros reais.

---

> **Estado de segurança:** este programa não controla nenhuma máquina e não é um sistema de segurança. O que produz deve ser verificado por uma pessoa antes de se executar algo numa máquina; nada disto correu em hardware real.


## 📋 Num relance

| | |
|---|---|
| Versão | `0.2.6` |
| Maturidade | Funcional |
| Testes | 381 |
| Tecnologias | Rust |
| Em hardware real | Não experimentado: nada disto correu numa máquina |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Núcleo | 🟡 | corrige o Z de um programa G-code com o mapa de alturas da mesa, partindo os movimentos em pedaços que seguem a superfície; testado num computador com entradas normais e danificadas, não com uma coleção de ficheiros reais. |
| Linha de comandos | 🟡 | `eh3d-autolevel` executa as mesmas funções da biblioteca e imprime o resultado; cada erro volta como mensagem e código de saída diferente de zero. |
| Testes | 🟡 | 381 testes passam (`cargo test`), com casos normais, casos-limite e entradas danificadas. Incluem uma simulação com semente fixa de uma sessão de apalpação com as falhas do nó apalpador, com falhas injetadas e recuperação. |
| Segurança | 🟡 | Rust seguro e simples (`forbid(unsafe_code)`): nada entra em pânico com os ficheiros recebidos e um valor mau é um erro com o seu motivo; sem revisão independente. |
| Janela | 🟠 | Escrita (egui, `--features gui`): abrir ou largar um programa e um mapa de alturas, simular uma mesa, ver a mesa como malha colorida e as trajetórias niveladas, zoom e deslocamento, ajustar o nivelamento, exportar; a sua lógica está testada, só foi vista na imagem deste README. |
| Hardware real | 🔴 | Não experimentado: nada disto foi executado numa máquina. |
| Documentação | 🟡 | README em oito idiomas, o registo de alterações e as duas imagens desenhadas a partir de `docs/`. |

## 🎯 Visão geral

* **O programa** (`src/gcode.rs`): um movimento de corte (G1) é partido em pedaços não mais compridos do que o comprimento escolhido e cada pedaço recebe o Z que o mapa dá para o seu fim; um movimento rápido (G0) só é corrigido se tiver Z. O zero da correção é um ponto de referência, onde se fixou o Z do trabalho. O zero da correção é o mesmo do EH3D-ISOCAM: a profundidade do programa mais a altura do mapa no ponto menos a sua altura onde o zero de Z foi definido. Um programa que o EH3D-ISOCAM já escreveu a seguir um mapa de alturas é recusado, para a correção não ser aplicada duas vezes (`isocam-levelled = accept` aceita-o na mesma).
* **A superfície** (`src/surface.rs`): bilinear (a do mapa do EH3D-COMMON) ou bicúbica (Catmull-Rom), que passa por todos os pontos medidos e segue melhor uma mesa curva; fora da grelha usa-se a altura da borda mais próxima. `correct` conta os pontos que ficam fora da área medida e avisa, tal como quando o ponto de referência está fora dela.
* **O que é recusado**, com o número da linha: distâncias relativas (G91, salvo com `relative-distances = convert`), polegadas (G20, salvo com `inches = convert`), arcos (G2, G3, salvo com `arcs = cut`), um movimento antes de qualquer G0 ou G1, um número que não o é, uma coordenada, escrita ou corrigida, além de um milhão de milímetros, um movimento que daria mais de cem mil pedaços e um mapa com pontos por medir.
* **Linha de comandos estrita:** uma opção mal escrita (`--powr`) ou uma palavra a mais é um erro que a nomeia, não algo que se ignora; caso contrário o programa faria a sua saída com os valores por omissão.
* **Nunca nivelado duas vezes:** o programa corrigido começa com uma linha de comentário (`(eh3d-autolevel VERSÃO map=HASH ref=X,Y método seg=N)`) que diz que foi nivelado e com que mapa; um programa que a traga é recusado com a sua linha, porque corrigi-lo outra vez somaria duas vezes a correção da mesa.
* **Os códigos que movem a origem são recusados:** G10, G28, G30, G38, G43, G53, G92 e qualquer outro código G que não seja um movimento simples nem uma definição que deixe a posição como está param o programa com o número da linha (antes eram convertidos em movimentos para Z0); uma espera (G4) e a linha `%` do início e do fim de um programa passam sem alterações, e um mapa sem altura finita é recusado em vez de escrever `Z NaN`.
* **Uma linha que não se consegue ler por inteiro é recusada:** um `*` que não é a soma de verificação, uma palavra escrita duas vezes, dois códigos de movimento ou do fuso numa linha, uma linha de parâmetro com algo depois da atribuição e um carácter de controlo param o programa com o número da linha.
* **`--dry-run`:** `apply` calcula o resultado e conta-o (movimentos, pedaços acrescentados, deslocamento de Z) sem escrever o ficheiro de saída, que então pode ser omitido.
* **Um ponto de referência fora da área medida não é escrito:** quando `--ref` fica fora do mapa, todas as alturas do programa vêm de um palpite; `apply` não escreve nada e diz a que distância fica; `--allow-reference-outside` escreve na mesma, com o aviso. `--dry-run` falha da mesma forma sem a opção, e a janela só escreve se a sua caixa para escrever na mesma estiver assinalada.

## 🧩 Papel no EH3D

EH3D-AUTOLEVEL é um programa da EH3D Fabrication Suite. Funciona como biblioteca e linha de comandos e, compilado com `--features gui`, como janela com o aspeto que os outros programas da suíte partilham. Lê e escreve ficheiros simples, por isso pode ser usado sozinho ou entre os outros programas.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-AUTOLEVEL: quem o usa, o que contém e de que depende" width="100%">
</p>


Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/autolevel-01-window.png" alt="A janela com um programa e um mapa de alturas de exemplo" width="100%">
</p>

<p align="center"><em>A janela com um programa e um mapa de alturas de exemplo: a mesa colorida de baixo para alto, os pontos medidos e o trajeto do programa, com o resumo do mapa à esquerda.</em></p>

## ✨ Funcionalidades

* **Biblioteca e linha de comandos:** cada comando de `eh3d-autolevel` é uma função da biblioteca, por isso outro programa da suíte pode chamá-la sem lançar um processo.
* **Testes com entradas danificadas:** os testes também dão ficheiros vazios, lixo, números enormes e ficheiros cortados, e nenhum pode entrar em pânico.
* **Sem adivinhar:** um valor sem sentido é um erro que diz qual e porquê, nunca um resultado que apenas parece certo.
* **Sem código unsafe:** `#![forbid(unsafe_code)]` na biblioteca e no programa.
* **Ficheiros guardados com a marca UTF-8:** um mapa, um programa ou um ficheiro de definições (também o da ligação ao servidor, que agora tem o limite de tamanho dos outros) que comece pela marca que alguns editores do Windows escrevem é lido como se a marca não existisse.
* **As linhas que não são movimentos passam tal como estão:** os comandos `$`, as atribuições `#` e as mensagens `M117` e `M118` escrevem-se como estão, a soma de verificação de uma linha numerada não é uma palavra, as palavras de fuso e de refrigerante (`M3` a `M9`) de um movimento cortado vão com a sua primeira peça e as de fim (`M0`, `M1`, `M2`, `M30`) com a última, `--max-lines` (5000000 por omissão) recusa um programa com mais linhas de saída. Um movimento manual (`$J=`), a procura da origem (`$H`) e qualquer outro comando `$` que não seja apenas de consulta (`$`, `$$`, `$#`, `$G`, `$I`, `$N`) são recusados com a sua linha, tal como uma linha com um retorno de carro no meio; a saída de `apply` e de `stream --out` nunca é o programa nem o mapa que são lidos. Uma linha que passa e cujo comentário contém `!`, `~` ou `?`, que o GRBL obedece de imediato, para o `stream`; o `apply` e a janela escrevem o programa e avisam com a primeira linha assim (`realtime-character`). As letras acentuadas e os outros caracteres fora do ASCII são aceites num comentário e as linhas que passam levam-nos como `_`, porque o GRBL toma alguns dos seus bytes por comandos; fora de um comentário, um carácter destes para o `stream`.
* **Os eixos rotativos A, B e C são interpolados:** quando um movimento de corte é cortado em peças, as suas palavras `A`, `B` e `C` vão em linha reta do valor que tinham para o do movimento (são modais e começam em 0), com as mesmas casas decimais que X, Y e Z; a última peça acaba exatamente no destino e o Z da mesa continua a vir só de X e Y. Um programa sem palavras rotativas escreve-se como antes.
* **Compensação de Z pela rotação do eixo A:** com `a-axis-compensation = tilt` e `a-axis-radius-mm = r` (ou `--a-compensation tilt --a-radius r`), ao Z de cada movimento escrito soma-se `r * (1 - cos A)` depois da altura da mesa, com A em graus tal como o movimento a deixa (interpolada peça a peça); por omissão é `off`, que não altera nenhuma saída, e um aviso na saída de erros diz quando foi aplicada. A fórmula está em `docs/a-axis-compensation.md`.
* **Os eixos B e C:** o eixo B (uma rotação em torno de Y) tem a mesma compensação com o seu próprio raio (`b-axis-compensation = tilt` e `b-axis-radius-mm` no ficheiro, `--b-compensation` e `--b-radius`) e as duas somam-se; o eixo C roda em torno de Z, não altera nenhuma altura e não precisa de nenhuma (as suas palavras são transportadas e interpoladas como as de A e B). Uma máquina simulada percorre o programa nivelado e verifica a profundidade abaixo da mesa; nada foi executado numa máquina com eixos rotativos. **Um corte antes de se conhecerem X e Y:** por omissão é recusado, com o número da linha, um corte (G1, G2, G3) que omite um X ou um Y que o programa ainda não definiu; `unknown-axis = assume-zero` (`--unknown-axis assume-zero`) considera que o programa começa em 0 em cada eixo.
* **O programa nivelado começa com o cabeçalho padrão:** o gerador e a sua versão, as unidades, o programa de origem com o seu SHA-256 e as ferramentas, como linhas de comentário antes da marca; os testes voltam a ler o resultado com o leitor da suite e não encontram nenhum aviso, nenhum movimento rápido para dentro do material nem nenhum corte com o fuso parado.
* **Leituras duvidosas, a rugosidade do mapa e os pontos por medir:** `info` e `apply` mostram um ponto do mapa que lê mais de `--spike MM` (ou `spike-mm` no ficheiro de definições, de 0 a 10 mm, 0,1 por predefinição, 0 para não verificar) acima ou abaixo do que dão os seus vizinhos (uma sonda que escorregou, uma apara debaixo da ponta), listando apenas o ponto que mais se afasta (um canto mau é julgado pelos dois pontos em linha ao seu lado); `apply` não escreve então nada a não ser que se dê `--accept-doubtful` (ou `doubtful-readings = accept`); `info` imprime ainda a área e o espaçamento da grelha, a rugosidade (a distância quadrática média ao plano mais próximo) e os números dos pontos que não foram medidos. `--json` imprime o resultado de `info` ou de `apply` como um único objeto JSON para outros programas, e `demo-map` aceita `--noise MM`, `--seed N` e `--bad COL,LINHA,MM` para criar um mapa simulado com erros de leitura e um ponto mau, de modo a poder experimentar a verificação. Testado apenas num computador.
* **Mapas de alturas dentro de um projeto `.eh3d`** (`src/eh3dfile.rs`): `project save-map` guarda um mapa na pasta `heightmaps/` do ramo `autolevel/` de um projeto que já existe, `project maps` lista-os e `project load-map` escreve um de volta num ficheiro. Só esse ramo é escrito, o ficheiro tem de ser um mapa, um mapa com uma leitura duvidosa não é guardado sem `--accept-doubtful`, um projeto guarda no máximo 64 mapas e um mapa nunca é escrito por cima do projeto. O `apply` verifica depois o ficheiro que volta como qualquer outro mapa.
* **Validação, relatórios e apalpação simulada** (`src/report.rs`, `src/probe.rs`): o `check` só aprova um mapa (ou todos os de um projeto) quando todos os pontos foram medidos e nenhuma leitura é duvidosa, termina com 1 quando não e escreve um relatório nos oito idiomas (`--report`, `--json`). `apply`, `stream` e `info` aceitam também um projeto `.eh3d` como mapa (`--map-name` se guardar mais de um) e `project remove-map` retira um mapa. `probe-sim` mede a mesa simulada ponto a ponto, volta a tentar onde o apalpador não responde bem, mede de novo os pontos duvidosos e continua uma sessão interrompida (`--resume`). Tudo é simulado: nenhum apalpador real foi lido.
* **Arcos partidos em pedaços (desligado por omissão):** com `arcs = cut` no ficheiro de configuração (ou `--arcs cut`), um arco (G2, G3 no plano de X e Y, com I e J, com R ou como círculo completo) é partido em pedaços retos cujas extremidades estão sobre a circunferência; `arc-tolerance-mm` (de 0,001 a 1 mm, 0,01 por omissão; `--arc-tolerance`) é o máximo que um pedaço se pode afastar do arco, um pedaço nunca é mais comprido do que o segmento, cada pedaço recebe o Z que o mapa dá para a sua extremidade e o Z avança em linha reta ao longo do arco (uma hélice). Um arco sem centro, com um raio demasiado pequeno ou com uma extremidade que não está na circunferência é recusado com o número da linha. Testado apenas num computador.
* **Distâncias relativas, polegadas e os outros planos:** `relative-distances = convert` (`--relative convert`) transforma G91 em distâncias absolutas e `inches = convert` (`--inches convert`) transforma G20 em milímetros (pelo menos 5 casas decimais); um programa convertido dá exatamente a mesma saída que o mesmo programa escrito em milímetros absolutos, e uma distância relativa de um eixo que o programa ainda não definiu é recusada. Ambas vêm desligadas. Com `arcs = cut`, os arcos de G18 (deslocamentos K e I) e de G19 (J e K) também são cortados. Um programa com comentários em Latin-1 é lido, e esses caracteres são escritos como `_`. A janela também abre um projeto `.eh3d` como mapa de alturas e pergunta qual quando guarda vários. Experimentado apenas em computador.
* **A correção enquanto o programa é enviado:** `eh3d-autolevel stream MAP.txt IN.nc` passa o programa por um emissor que o nivela linha a linha, como faria um programa de envio, para uma máquina simulada. Pára, com o fuso desligado e a ferramenta levantada, e termina com o código 1 quando uma linha sai da área medida em mais de `stream-outside-mm`, desceria abaixo de `stream-min-z-mm`, recebe uma correção de Z além de `stream-max-shift-mm` ou não pode ser nivelada; dessa linha não se envia nada. Os limites e `stream-safe-z-mm` são chaves do ficheiro de configuração com valores por omissão prudentes. Nada é enviado a uma máquina real e o programa de envio da suíte ainda não o chama. Um envio que chega ao fim também é inconclusivo, e termina com 1, quando o programa não tem movimentos: isso não é uma aprovação. Um ponto de referência fora da área medida é recusado antes de se enviar o que quer que seja: o `stream` termina com 1 e não guarda nada (`--out` não é escrito e `--json` não imprime relatório), salvo se for dado `--allow-reference-outside`; com ela a execução continua e é inconclusiva, com 1. Uma coordenada corrigida além de 1000000 mm pára o envio com o número da sua linha. `inconclusive-exit-zero = yes` no ficheiro de definições termina essa execução com 0, e a saída continua a dizê-lo.
* **Proteções do percurso e dos ficheiros:** um movimento rápido (G0) que atravessaria a mesa é recusado com a sua linha, tal como as chamadas de subprogramas (M97, M98, O) e um arco cujo fim se afasta mais de 0,05 mm do seu círculo; uma rotação só de A ou B leva o Z do novo ângulo quando a compensação está ativa. `stream` recusa um mapa com leituras duvidosas como o `apply`, e o que `--out` guarda leva a marca, por isso nunca é nivelado duas vezes. A janela diz quantos pontos ficam fora da área medida, marca um programa feito com um mapa simulado e pergunta antes de substituir um ficheiro que não é seu. `check` diz que pontos um mapa pequeno não pode avaliar. Experimentado apenas num computador.
* **A posição inicial:** `--start X,Y,Z` ou `--start-report FICHEIRO` (um relatório de estado do GRBL guardado ou a resposta a `M114` do Marlin, lidos com os leitores do crate de controladores da suíte) diz onde está a ferramenta quando o programa começa, em vez de supor 0 em cada eixo; o Z que uma máquina indica já inclui a correção da mesa, por isso o Z próprio do programa calcula-se a partir dele. Uma máquina em movimento ou em alarme, ou um relatório sem o desvio de trabalho, não dá posição. Testado contra o GRBL simulado da suíte, não contra uma máquina real.

## 🔒 Segurança e proteção

| Ameaça | Defesa |
|---|---|
| Um ficheiro danificado, cortado ou vazio | sem pânico: os testes cortam uma entrada válida em cada posição e dão lixo |
| Um número sem sentido (negativo, não finito, absurdamente grande) | recusado com um erro que nomeia o valor; nada é arredondado para algo plausível |
| Uso inseguro de memória | Rust seguro e simples com `forbid(unsafe_code)` |

**O que não é defendido:** um resultado produzido sem erros não é um resultado verificado. Nada aqui conhece os limites de uma máquina e o programa não teve revisão independente. Comunique uma vulnerabilidade em privado (ver [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

A biblioteca é `eh3d_autolevel` (`use eh3d_autolevel::...`); a linha de comandos é `eh3d-autolevel`. Os comandos são estes; cada um imprime o resultado na saída padrão e comunica um erro na saída de erros com um código de saída diferente de zero. Nada passa pela rede, a não ser que se peça o modo servidor (ver Configuração).

```text
eh3d-autolevel apply MAP.txt IN.nc OUT.nc [--segment 1.0] [--ref X,Y] [--bicubic] [--max-lines 5000000] [--decimals 3] [--warn-shift MM] [--a-compensation off|tilt] [--a-radius MM] [--spike MM] [--accept-doubtful] [--max-shift MM] [--min-z MM] [--arcs refuse|cut] [--arc-tolerance MM] [--relative refuse|convert] [--inches refuse|convert] [--start X,Y,Z | --start-report FILE] [--config FILE] [--dry-run] [--allow-reference-outside] [--json]
eh3d-autolevel stream MAP.txt IN.nc [--out FILE] [--arcs refuse|cut] [--relative refuse|convert] [--inches refuse|convert] [--start X,Y,Z | --start-report FILE] [--config FILE] [--allow-reference-outside] [--json]   levels the program line by line as an emitter would send it, to a simulated machine; exit code 1 when it stops or is inconclusive
eh3d-autolevel project save-map PROJECT.eh3d MAP.txt [--name NAME] [--spike MM] [--accept-doubtful]   keeps a height map in heightmaps/ of the branch autolevel/ of a .eh3d project
eh3d-autolevel project maps PROJECT.eh3d [--json]   the maps the project keeps
eh3d-autolevel project load-map PROJECT.eh3d NAME OUT.txt   writes a map of the project to a file
eh3d-autolevel project remove-map PROJECT.eh3d NAME   takes a map out of the project
eh3d-autolevel check MAP.txt|PROJECT.eh3d [--map-name NAME] [--spike MM] [--report FILE] [--json]   validates the map or every map of the project (exit code 1 when one does not pass)
eh3d-autolevel probe-sim OUT.txt X0 Y0 X1 Y1 COLS ROWS [--noise MM] [--seed N] [--fault COL,ROW,KIND[,MM]] [--attempts N] [--stop-after N] [--resume] [--report FILE] [--json]   a probing session on the simulated table
eh3d-autolevel config                            every setting with its default, as a file
eh3d-autolevel info MAP.txt [--spike MM] [--json]   how many points, the area, the spread, the tilt and the roughness of the table, the points not measured and the doubtful readings
eh3d-autolevel demo-map OUT.txt X0 Y0 X1 Y1 COLS ROWS [--noise MM] [--seed N] [--bad COL,ROW,MM]    a map of a simulated tilted table with a bump
eh3d-autolevel [gui] [FILE...]                   the window (a build with --features gui); with no arguments it opens
eh3d-autolevel server [status] [--config FILE]   the link to the EH3D server and what it answers
eh3d-autolevel gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
```

## ⚙️ Configuração

Um pequeno ficheiro de definições (`chave = valor`, uma por linha, `#` começa um comentário) guarda o que vale a pena ajustar; tem muitas chaves (`eh3d-autolevel config` mostra todas), entre elas `decimals`, com quantas casas decimais se escrevem X, Y e Z no programa nivelado (3 por omissão, de 1 a 6), e `max-lines`, o máximo de linhas do programa nivelado (5000000 por omissão, de 1 a 100000000). `eh3d-autolevel config` imprime o ficheiro com cada valor por omissão (`examples/autolevel.cfg` é esse ficheiro), `--config FICHEIRO` lê um e `--decimals N` e `--max-lines N` dão as mesmas chaves na linha de comandos e prevalecem sobre o ficheiro. Um valor sem sentido é um erro que diz a sua linha. O resto é dado como argumentos da linha de comandos (ver Interfaces) e cada valor por omissão está escrito na ajuda do comando (`eh3d-autolevel help`). Os limites fixos são constantes com nome no código, cobertas por testes. `warn-shift-mm` é a correção de Z, em mm, acima da qual o `apply` mostra um aviso na saída de erros (0 por omissão: sem aviso; de 0,001 a 100); `--warn-shift MM` indica-a na linha de comandos e prevalece sobre o ficheiro, e o programa corrigido é escrito na mesma. `a-axis-compensation` (`off` ou `tilt`, `off` por omissão; `--a-compensation`) e `a-axis-radius-mm` (a distância em mm do eixo A ao corte, de -1000 a 1000 e diferente de 0 com `tilt`; `--a-radius`) somam a Z a correção que a rotação do eixo A traz (ver `docs/a-axis-compensation.md`); as opções prevalecem sobre o ficheiro. `spike-mm` é quanto, em mm, um ponto do mapa pode ler diferente do que dão os seus vizinhos antes de `apply` e `info` o mostrarem como leitura duvidosa (0,1 por predefinição, de 0 a 10; 0 não verifica); `--spike MM` indica-o na linha de comandos e prevalece sobre o ficheiro. `arcs` (`refuse` ou `cut`, `refuse` por omissão; `--arcs`) e `arc-tolerance-mm` (de 0,001 a 1, 0,01 por omissão; `--arc-tolerance`) dizem se um arco é partido em pedaços e quanto um pedaço se pode afastar dele; `stream-min-z-mm` (-10 por omissão), `stream-max-shift-mm` (2 por omissão, 0 sem limite), `stream-outside-mm` (0 por omissão) e `stream-safe-z-mm` (5 por omissão) são os limites do emissor de `stream`. `apply` também não escreve nada, e um ensaio em seco falha, quando a correção de Z ultrapassa `apply-max-shift-mm` num sentido ou noutro (2 mm por omissão, 0 sem limite, de 0,001 a 100; `--max-shift MM`) ou um Z corrigido desce abaixo de `apply-min-z-mm` (-10 mm por omissão, de -1000 a 0; `--min-z MM`): uma leitura errada em milímetros cravaria a ferramenta na placa. `doubtful-readings` (`refuse` por omissão, ou `accept`; `--accept-doubtful`) diz se um mapa com leituras duvidosas é escrito na mesma. `apply` avisa quando o programa sai da área medida e não escreve nada, e o ensaio em seco falha, quando sai mais do que `apply-outside-mm` (1 mm por omissão, de 0 a 100; `--max-outside MM`). A janela respeita as mesmas chaves quando um ficheiro de definições terminado em `.cfg` é largado sobre ela ou indicado com os ficheiros a abrir.

**Modo servidor.** `apply --to-server` guarda no servidor EH3D, como artefacto, o programa corrigido, com o mapa, o método e os números da execução, `info --json --to-server` guarda o JSON do mapa e `demo-map --to-server` o mapa que acabou de escrever, para que os outros programas da suite (o ISOCAM também lê o mapa de alturas) os encontrem lá. A ligação é o cliente único da suite (`eh3d-serverclient` do EH3D-COMMON) e as suas chaves ficam no ficheiro de definições: `server_address` (`host:port`; vazio significa desligado), `server_token` (só de escrita, nunca é mostrado), `server_machine`, `server_timeout_s` (1 a 120, 15 por omissão), `server_retries` (0 a 5, 2 por omissão), `server_mdns` (`off` por omissão) e `server_max_answer_mib` (1 a 256, 8 por omissão). As recusas do servidor são explicadas pelo seu código no idioma do sistema. `eh3d-autolevel server status --config FILE` mostra as definições (o token como `***`) e o que o servidor responde. Não se envia nada sem endereço e o trabalho local nunca depende do servidor.

## 🚀 Início rápido

Precisa de uma cadeia de ferramentas Rust estável (1.88 ou mais recente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/table.txt
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Para tirar uma captura da janela sem a abrir à mão, execute-o com `--shot FICHEIRO.png` (também `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): abre-se com esse tamanho, guarda o PNG, não guarda definições e fecha-se sozinho (código de saída 0 se o ficheiro foi escrito, 1 se não, 2 se os argumentos estiverem errados).

## 🧪 Testes

O conjunto tem 381 testes (`cargo test`, executados em Windows e Linux no CI). Verificam os casos normais, os casos-limite e as entradas danificadas: ficheiros vazios, lixo e ficheiros cortados nunca provocam pânico. O CI executa ainda `cargo fmt --check`, `cargo clippy` com avisos como erros e `python -I tools/ci_validate.py`.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`; cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilam o programa, `test.bat` / `test.sh` executam os testes e `run.bat` / `run.sh` executam-no com um exemplo. As versões são publicadas no GitHub.

### Transferências

Cada versão traz o programa com a sua janela para Windows (64 e 32 bits), Linux (64 bits) e macOS (Apple silicon e Intel), como `<nome>-<versão>-<sistema>.zip` (Windows) ou `.tar.gz` com o programa, a licença, o leia-me, o ícone e os exemplos. Os ficheiros são construídos pelo GitHub Actions, constam, com o seu SHA-256, de `eh3d-release.json` e estão assinados com a chave da EH3D. Para verificar uma transferência, compare o seu hash com o ficheiro `.sha256` que a acompanha (`sha256sum -c`) e verifique a assinatura com o ficheiro `.sig` que a acompanha (`ssh-keygen -Y verify`). Cada versão tem também um ficheiro `SHA256SUMS` com o SHA-256 de todos os seus ficheiros (`sha256sum -c --ignore-missing SHA256SUMS`); as versões publicadas antes de este ficheiro ser acrescentado não o têm.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-AUTOLEVEL" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-AUTOLEVEL/
├── src/
│   ├── lib.rs                                   a biblioteca: o que cada comando usa
│   ├── main.rs                                  a linha de comandos
│   ├── cli_args.rs                              os argumentos da linha de comandos, o mesmo ficheiro em cada utilitário pequeno
│   ├── config.rs                                o ficheiro de definições: as casas decimais e o limite de linhas do programa
│   ├── gcode.rs                                 uma parte da lógica
│   ├── arcs.rs                                  arcos (G2, G3) partidos em pedaços retos dentro de uma tolerância
│   ├── stream.rs                                o emissor que nivela linha a linha, os seus limites e uma máquina simulada
│   ├── start.rs                                 a posição inicial, lida de um controlador ou de um relatório guardado
│   ├── surface.rs                               uma parte da lógica
│   ├── gui.rs                                   a janela (egui, com a funcionalidade gui): desenha o estado e transmite o que a pessoa faz
│   ├── lang.rs                                  as palavras da janela nos oito idiomas
│   ├── window.rs                                o estado da janela sem ecrã: programa, mapa, definições e exportação
│   ├── apply_limits.rs                          os limites que `apply` respeita antes de escrever um programa nivelado: a maior correção de Z
│   ├── eh3dfile.rs                              o projeto .eh3d: os mapas de altura de uma mesa guardados no ramo autolevel/
│   ├── probe.rs                                 a sessão de apalpação e o seu apalpador simulado
│   ├── report.rs                                a validação de um mapa e o seu relatório
│   └── server.rs                                o modo servidor: o resultado do programa guardado no servidor EH3D como artefacto
├── tests/
│   ├── fuzz.rs                                  testes com semente fixa: ficheiros danificados, cortes e números estranhos
│   ├── a_axis.rs                                testes da correção de Z pelo eixo A, das suas chaves e opções
│   ├── arcs.rs                                  testes do corte de arcos, da sua tolerância e das suas definições
│   ├── convert.rs                               testes de G91/G20, dos planos G18/G19, do Latin-1 e projetos
│   ├── streaming.rs                             testes do emissor: a paragem segura, os limites e o comando com o código 1
│   ├── start_pos.rs                             testes da posição inicial lida de uma máquina simulada e de relatórios
│   ├── rotary_axes.rs                           testes dos eixos B e C e da máquina simulada que verifica a profundidade
│   ├── autolevel.rs                             testes da biblioteca e da linha de comandos
│   ├── decimals.rs                              testes das casas decimais das coordenadas e do ficheiro de definições
│   ├── dry_run.rs                               testes de --dry-run: conta o mesmo e não escreve nada
│   ├── rotary.rs                                testes da interpolação de A, B e C e do limite de linhas do ficheiro de definições
│   ├── readme.rs                                testes que executam o que o README e os scripts run prometem
│   ├── strict.rs                                testes da marca de um programa nivelado e da linha de comandos estrita
│   ├── window_cli.rs                            testes de que uma compilação sem a funcionalidade gui continua a ser só linha de comandos
│   ├── warn_shift.rs                            testes do aviso para uma correção de Z acima de um limite e da sua chave de definições
│   ├── reqs.rs                                  testes do registo de requisitos
│   ├── zero.rs                                  o zero comum com o ISOCAM e sem segundo nivelamento
│   ├── apply_limits.rs                          testes dos limites de `apply`: uma sonda que escorregou e um Z que se move demasiado
│   ├── behaviour.rs                             testes no limite exato de cada regra: palavras de G-code, coordenadas, o eixo A
│   ├── edge_cases.rs                            testes de casos limite: um mapa sem largura ou altura, alturas enormes, programas estranhos
│   ├── generated_gcode.rs                       testes que leem de volta o G-code escrito e o percorrem com rigor
│   ├── map_checks.rs                            testes das verificações do mapa de alturas: leituras duvidosas, rugosidade
│   ├── more.rs                                  mais testes: a marca de um programa nivelado e a superfície bicúbica
│   ├── outside.rs                               testes de que um programa fora da área medida é contado e avisado
│   ├── private_corpus.rs                        testes dos leitores sobre uma coleção privada de ficheiros de amostra
│   ├── probe_session.rs                         testes de uma sessão de apalpação contra um gémeo do nó da sonda, com as suas falhas
│   ├── project_maps.rs                          testes dos mapas de altura num projeto `.eh3d`: só em autolevel/, verificados
│   ├── map_reports.rs                           testes do `check`, do seu relatório e dos mapas de um projeto usados pelos comandos
│   ├── sim_probing.rs                           testes da sessão de apalpação simulada e do `probe-sim`
│   ├── read_limit.rs                            testes do limite de tamanho dos ficheiros que a linha de comandos lê
│   ├── stream_reference.rs                      testes de que `stream` recusa um ponto de referência fora da área medida
│   └── unknown_axis.rs                          testes de um movimento que omite um eixo ainda não definido: tomado como 0 ou recusado
├── examples/
│   ├── autolevel.cfg                            o ficheiro de definições com cada definição e o seu valor por omissão
│   ├── sample.nc                                um exemplo para experimentar o programa
│   └── table.txt                                um exemplo para experimentar o programa
├── docs/
│   ├── NOT_YET.md                               boas ideias fora desta versão, com o porquê e o quando
│   ├── REQUIREMENTS.md                          o registo de requisitos: estado, evidência e teste de cada um
│   ├── SCOPE.md                                 para que serve, o que não fará e o que nunca decide
│   ├── STATUS.md                                o que existe, o que falta e o que continua em aberto
│   ├── THREAT_MODEL.md                          o modelo de ameaças: o que se protege e em que não se confia
│   ├── a-axis-compensation.md                   a fórmula da correção de Z pela rotação do eixo A, com valores calculados
│   ├── architecture.json                        dados da imagem de Arquitetura
│   ├── structure.json                           dados da imagem de Estrutura
│   └── THIRD_PARTY_NOTICES                      os avisos de terceiros: os crates com que o programa é compilado e as suas licenças
├── tools/                                       verificação da CI e do README e ferramentas de imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o workspace e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* A janela ainda não foi vista num ecrã e não pode medir uma mesa: o mapa abre-se de um ficheiro ou simula-se.
* Não foi experimentado numa máquina nem com uma coleção de ficheiros reais e não teve revisão independente.
* Os arcos são recusados enquanto `arcs = cut` não os partir em pedaços, assume-se que o programa começa em X0 Y0 Z0 enquanto a posição inicial não for dada, o emissor só é testado contra uma máquina simulada e o mapa vem da sonda da suíte ou de uma mesa simulada, não de uma medição real.

**A seguir**

* Fazer com que o programa de envio da suíte chame o emissor, ler a posição inicial de uma máquina real, arcos nos planos X–Z e Y–Z e arcos mantidos como arcos.
* Ver a janela num ecrã e terminá-la.
* Experimentá-lo com ficheiros reais e com os outros programas da suíte.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): o contentor de projeto e os tipos partilhados da suíte
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): o programa de controlo de máquina
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): a fresagem de isolamento do cobre
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): o programa de fresagem de contorno
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): a verificação do G-code antes de chegar a uma máquina

## 📚 Documentação

* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Modelo de ameaças](docs/THREAT_MODEL.md): o que o programa protege, em que não confia e o que fica em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.
* [Dados de arquitetura e estrutura](docs/architecture.json): os dados a partir dos quais as duas imagens são desenhadas.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tudo tem de passar. Veja [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` por `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatos: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
