use crate::model::SceneCommand;

pub(crate) fn append_command(
    mut commands: Vec<SceneCommand>,
    command: SceneCommand,
) -> Vec<SceneCommand> {
    let merged = match (commands.last(), &command) {
        (
            Some(SceneCommand::Advance { elapsed: earlier }),
            SceneCommand::Advance { elapsed: later },
        ) => Some(SceneCommand::Advance {
            elapsed: earlier.saturating_add(*later),
        }),
        (
            Some(SceneCommand::SetBinding { id: earlier, .. }),
            SceneCommand::SetBinding { id: later, .. },
        ) if earlier == later => Some(command.clone()),
        _ => None,
    };
    if merged.is_some() {
        commands.pop();
    }
    commands.push(merged.unwrap_or(command));
    commands
}
