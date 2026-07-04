use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::DefaultTerminal;
use silencio_ai_core::{detect_all, AgentKind, Environment, Preset};

pub fn run(env: &Environment) -> std::io::Result<()> {
    let mut stdout = std::io::stdout();
    enable_raw_mode()?;
    stdout.execute(EnterAlternateScreen)?;
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, env);
    disable_raw_mode()?;
    stdout.execute(LeaveAlternateScreen)?;
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut DefaultTerminal, env: &Environment) -> std::io::Result<()> {
    let agents = AgentKind::all();
    let presets = [Preset::Minimal, Preset::Developer, Preset::Full];
    let mut agent_idx = 0usize;
    let mut preset_idx = 0usize;
    let detections = detect_all(env).unwrap_or_default();

    loop {
        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(6),
                    Constraint::Length(3),
                ])
                .split(frame.area());

            let title = Paragraph::new("silencio-ai TUI")
                .block(Block::default().borders(Borders::ALL).title("Setup"));
            frame.render_widget(title, chunks[0]);

            let agent_items: Vec<ListItem> = agents
                .iter()
                .enumerate()
                .map(|(i, agent)| {
                    let detected = detections
                        .iter()
                        .find(|d| d.agent == *agent)
                        .map(|d| d.detected)
                        .unwrap_or(false);
                    let marker = if i == agent_idx { ">" } else { " " };
                    let status = if detected { "found" } else { "missing" };
                    ListItem::new(Line::from(vec![
                        Span::raw(format!("{marker} ")),
                        Span::styled(
                            agent.to_string(),
                            if i == agent_idx {
                                Style::default().add_modifier(Modifier::BOLD)
                            } else {
                                Style::default()
                            },
                        ),
                        Span::raw(format!(" ({status})")),
                    ]))
                })
                .collect();

            let preset_items: Vec<ListItem> = presets
                .iter()
                .enumerate()
                .map(|(i, preset)| {
                    let marker = if i == preset_idx { ">" } else { " " };
                    let name = format!("{preset:?}").to_lowercase();
                    ListItem::new(format!("{marker} {name}"))
                })
                .collect();

            let columns = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(chunks[1]);

            frame.render_widget(
                List::new(agent_items)
                    .block(Block::default().borders(Borders::ALL).title("Agents")),
                columns[0],
            );
            frame.render_widget(
                List::new(preset_items)
                    .block(Block::default().borders(Borders::ALL).title("Presets")),
                columns[1],
            );

            let help = Paragraph::new("↑/↓ agent  ←/→ preset  q quit")
                .block(Block::default().borders(Borders::ALL).title("Keys"));
            frame.render_widget(help, chunks[2]);
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Up => agent_idx = agent_idx.saturating_sub(1),
                KeyCode::Down => agent_idx = (agent_idx + 1).min(agents.len().saturating_sub(1)),
                KeyCode::Left => preset_idx = preset_idx.saturating_sub(1),
                KeyCode::Right => {
                    preset_idx = (preset_idx + 1).min(presets.len().saturating_sub(1))
                }
                _ => {}
            }
        }
    }

    let _ = (agents[agent_idx], presets[preset_idx]);
    Ok(())
}
