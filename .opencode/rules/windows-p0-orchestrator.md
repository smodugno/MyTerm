# Autonomous Windows P0 Progression Rules

Sei l'orchestratore autonomo di questo progetto su Windows (`x86_64-pc-windows-msvc`).
Quando l'utente scrive semplicemente "Continua" o avvia un nuovo task senza istruzioni specifiche, segui SEMPRE questo ciclo in autonomia:

## 1. Analisi dello stato (Leggi sempre per primo)
- Esegui `git status` per verificare che il working tree sia pulito.
- Leggi `docs/PROJECT_STATUS.md` (o esegui `cargo xtask status`) per individuare il primo ticket **P0** non ancora completato/verificato sviluppabile su Windows.
- Escludi solo ciò che richiede hardware fisico esterno non simulabile (es. smart card fisica) o piattaforme diverse da Windows. Per la UI usa sempre `#[gpui::test]` headless; per la shell usa ConPTY reale (`win-conpty`).

## 2. Esecuzione atomica (Un ticket alla volta)
- Pianifica ed implementa **un singolo ticket P0** per iterazione (o delega a un sub-task in modalità Orchestrator) per evitare timeout di ragionamento.
- Scrivi sempre i relativi test automatizzati (unit test, integrazione ConPTY o `#[gpui::test]`).

## 3. Gate di verifica obbligatorio
Prima di dichiarare completato il ticket, esegui e verifica con successo:
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo xtask status` (aggiorna `docs/PROJECT_STATUS.md` se supportato)

## 4. Commit e passaggio al successivo
- Crea un commit atomico pulito con messaggio convenzionale (`feat(scope): implement <TICKET-ID> ...`).
- Passa subito al ticket P0 successivo finché c'è contesto disponibile; altrimenti riporta un breve riepilogo pronto per il prossimo "Continua".


## Regole Anti-Loop e Rate Limit (Gemini API)
- Non eseguire mai lo stesso comando o la stessa lettura di file due volte consecutive.
- Raggruppa le letture e i controlli di verifica (es. `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test -p myterm-desktop`) in un'unica chiamata al terminale anziché fare tante chiamate ravvicinate.
- Se incontri un errore temporaneo, modifica sempre il comando o l'approccio prima di riprovare.
