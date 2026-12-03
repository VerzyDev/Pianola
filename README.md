# 🎹 Pianola

Player MIDI automático para o piano do **Heartopia**. Escolha uma música `.mid` e o Pianola toca no jogo por você, com um toque humanizado que soa como uma pessoa tocando.

Feito em Rust + Tauri: leve (~9 MB), rápido e com timing preciso.

![Pianola tocando no Heartopia](docs/principal.png)

> ⚠️ Projeto independente e não oficial. Não tem nenhuma ligação com o Heartopia ou com os desenvolvedores dele. Use por sua conta e risco (veja [Aviso](#%EF%B8%8F-aviso)).

## ✨ Recursos

- **Biblioteca de músicas**: arraste arquivos `.mid` para a janela. A lista fica salva entre as sessões e tem busca.
- **Mapeamento do Heartopia**: piano de 22 teclas com semitom, cobrindo 3 oitavas cromáticas (Dó3 a Dó6).
- **Tom automático**: escolhe sozinho a transposição em que mais notas cabem no piano.
- **Toque humanizado**: três níveis (Iniciante, Pro e Mestre) com variação no ritmo, no tempo de cada aperto e no dedilhado dos acordes. Também tem o modo Preciso e o modo Meu jeito, com ajuste manual.
- **Só toca com o jogo em foco**: pausa sozinho se você trocar de janela e continua quando você volta, então nenhuma tecla vai parar no chat ou em outro programa.
- **Atalhos globais**: controle tudo sem sair do jogo.
- **Ajustes**: velocidade, tom, faixas (instrumentos), limite de notas por acorde, contagem antes de tocar e o que fazer quando a música acaba (parar, repetir, próxima ou aleatória).

## 📥 Instalação

1. Baixe o **`Pianola-Setup.exe`** na página de [Releases](https://github.com/VerzyDev/Pianola/releases).
2. Execute o instalador. Ele não pede senha de administrador para instalar.
3. Se o Windows mostrar **"O Windows protegeu o computador"**, clique em **Mais informações → Executar assim mesmo**. O aviso aparece porque o instalador não tem assinatura digital paga.

Requer Windows 10 ou 11 (64 bits). Se faltar o WebView2 no seu PC, o instalador baixa sozinho.

## 📖 Tutorial

### 1. Configure o piano no Heartopia

1. Sente no piano dentro do jogo.
2. Abra as **Configurações** do piano (ícone de engrenagem).
3. Escolha **22 Teclas**.
4. Ligue **"Ativar semitom ao tocar"**.

Se você preferir jogar com o semitom desligado, desligue também a opção **"Semitom ativado no jogo"** no Pianola. Aí os sustenidos viram a nota natural mais próxima.

### 2. Abra o Pianola como administrador

Clique com o botão direito no Pianola e escolha **"Executar como administrador"**.

Isso é necessário quando o Heartopia roda como administrador. Sem isso, o Windows bloqueia as teclas que o Pianola envia ao jogo. Se o Pianola estiver sem essa permissão, ele mostra um aviso amarelo no topo.

### 3. Adicione músicas

Clique em **"Adicionar músicas"** ou arraste arquivos `.mid` para a janela. Clique numa música da lista para selecioná-la.

Ao selecionar, o Pianola:
- escolhe sozinho o melhor **tom** (você pode ajustar com `−`, `+` ou `✨ Auto`)
- mostra quantas notas cabem no piano sem mudar de oitava
- lista as **faixas** (instrumentos) do MIDI. A bateria já vem desligada, e você pode ligar ou desligar cada faixa.

### 4. Toque no jogo

**Pelo botão:**
1. Clique no ▶ do Pianola.
2. Volte para a janela do Heartopia durante a contagem (padrão: 3 segundos, ajustável de 0 a 30).
3. A música começa sozinha.

**Pelos atalhos, sem sair do jogo:**

| Tecla | Ação |
|---|---|
| `F8` | Música anterior |
| `F9` | Tocar / pausar |
| `F10` | Parar |
| `F11` | Próxima música |

Pelos atalhos a música começa na hora, sem contagem.

Com **"Só tocar com o jogo em foco"** ligado (padrão), o Pianola toca na janela que estava em foco quando a música começou. Se você trocar de janela, ele pausa sozinho e continua do mesmo ponto quando você voltar para o jogo.

### 5. Escolha o jeito de tocar

![Ajustes do Pianola](docs/ajustes.png)

No card **Jeito de tocar**:

| Modo | Como soa |
|---|---|
| 🌱 Iniciante | Alguém aprendendo: erra mais o tempo e dedilha os acordes devagar |
| 🎹 **Pro** (padrão) | Um pianista que toca bem: pequenas variações naturais |
| ✨ Mestre | Quase perfeito, com variações bem sutis |
| ⚡ Preciso | Exatamente no tempo do MIDI, sem variação (soa mecânico) |
| 🎛️ Meu jeito | Você ajusta cada detalhe nos controles |

Se você mexer em qualquer controle, o Pianola passa para o **Meu jeito** a partir dos valores do modo em que você estava. Para voltar ao padrão, use **"↺ Voltar para o humanizado (Pro)"**.

### 6. Outros ajustes

- **Velocidade**: de 0,25× a 2×, muda na hora, mesmo com a música tocando. "Normal" volta para 1×.
- **Notas por acorde**: limita quantas notas tocam ao mesmo tempo. "Só melodia" toca apenas a nota mais aguda, e de 2 em diante mantém sempre a nota mais grave (o baixo).
- **Quando a música acabar**: parar, repetir, tocar a próxima ou uma aleatória da lista.

### 7. Confira se o mapeamento está certo

Toque o arquivo [`exemplos/teste-escala-37-teclas.mid`](exemplos/teste-escala-37-teclas.mid). Ele sobe nota por nota, do Dó mais grave ao Dó mais agudo, passando por todas as 37 teclas. Se alguma nota sair errada, abra uma [issue](https://github.com/VerzyDev/Pianola/issues).

## 🎼 Mapeamento de teclas

Piano de 22 teclas com semitom no Heartopia:

| Oitava | Dó | Dó# | Ré | Ré# | Mi | Fá | Fá# | Sol | Sol# | Lá | Lá# | Si | Dó |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Aguda | `Q` | `2` | `W` | `3` | `E` | `R` | `5` | `T` | `6` | `Y` | `7` | `U` | `I` |
| Média | `Z` | `S` | `X` | `D` | `C` | `V` | `G` | `B` | `H` | `N` | `J` | `M` | |
| Grave | `,` | `L` | `.` | `;` | `/` | `O` | `0` | `P` | `-` | `[` | `=` | `]` | |

Notas fora desse alcance mudam de oitava para caber no piano.

## 🛠️ Compilar a partir do código

**Requisitos:**
- [Rust](https://rustup.rs) (stable)
- Windows 10 ou 11 com WebView2

**Rodar em modo de desenvolvimento:**

```
cd src-tauri
cargo run
```

**Gerar o executável e o instalador:**

Dê dois cliques em `build.bat`. Na primeira vez ele instala o `tauri-cli`, o que leva alguns minutos. Ele gera:

- `dist/Pianola.exe`: executável portátil
- `dist/Pianola-Setup.exe`: instalador

**Estrutura do projeto:**

```
src-tauri/src/
  main.rs      comandos e atalhos globais
  midi.rs      leitura do arquivo MIDI
  layout.rs    mapeamento de teclas do Heartopia
  player.rs    toque humanizado e reprodução
  input.rs     envio de teclas e foco de janela (Windows)
ui/
  index.html, style.css, app.js
```

## ⚠️ Aviso

O Pianola envia teclas para o jogo do mesmo jeito que qualquer auto-player de música. Ninguém pode garantir que o uso não leva a punições, e as regras do jogo podem mudar a qualquer momento. Para diminuir o risco:

- Leia os termos de uso do Heartopia.
- Use para tocar música, não para farmar recompensas ou conquistas.
- Não deixe tocando sozinho por horas (AFK).

## 📄 Licença

Código sob a licença [MIT](LICENSE).

A fonte Nunito incluída no app é distribuída sob a SIL Open Font License 1.1. Veja [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
