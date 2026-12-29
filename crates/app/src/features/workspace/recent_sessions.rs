//! "Recent sessions": the sessions screen for one workspace's folder, where
//! each conversation picked shows in an agent tab of its own.

use super::*;

impl Workspace {
    /// What Ctrl+Shift+O (⌘⇧O), and the menu and palette entries that show
    /// those keys, open: Recent sessions of the shown workspace. A window
    /// with no workspace, or a tab following another machine's session, gets
    /// the sessions screen acting on that tab, which lists that machine's
    /// conversations.
    pub(super) fn show_sessions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let other_machine = [
            self.active_session(),
            self.space_active_session(self.current),
        ]
        .into_iter()
        .flatten()
        .any(|session| session.read(cx).remote_session().is_some());
        if self.spaces.is_empty() || other_machine {
            self.open_sessions(window, cx);
        } else {
            self.open_recent_sessions(self.current, window, cx);
        }
    }

    /// Show the saved sessions of workspace `index`'s folder, newest first.
    /// The screen reads the session files and is handed no agent to switch:
    /// the session picked shows in the tab that already has it, else in a new
    /// agent tab of that workspace, so several can be open side by side.
    pub(super) fn open_recent_sessions(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((id, root)) = self
            .spaces
            .get(index)
            .map(|space| (space.id, space.root.clone()))
        else {
            return;
        };
        // Like Continue last session: a tab following another machine's
        // session reads that machine's conversations, never this computer's
        // files.
        if let Some(reason) = self
            .space_active_session(index)
            .and_then(|session| self.remote_refusal(Some(&session), cx))
        {
            window.push_notification(Notification::info(reason), cx);
            return;
        }
        if index != self.current {
            self.switch_workspace(index, window, cx);
        }
        let open_tabs = self.open_conversations(cx);
        let view = cx.new(|cx| SessionsView::new(root, None, None, open_tabs, window, cx));
        let subscription = cx.subscribe_in(
            &view,
            window,
            move |this, _, event: &SessionsEvent, window, cx| match event {
                SessionsEvent::Close => this.close_overlay(window, cx),
                SessionsEvent::NewSession => {
                    this.close_overlay(window, cx);
                    if let Some(index) = this.spaces.iter().position(|space| space.id == id) {
                        this.open_workspace_tab(index, PaneKind::Agent, window, cx);
                    }
                }
                SessionsEvent::Open { path, cwd } => {
                    this.close_overlay(window, cx);
                    this.open_conversation_in_own_tab(id, path.clone(), cwd.clone(), window, cx);
                }
                SessionsEvent::Renamed { files, name } => this.show_renamed(files, name, cx),
            },
        );
        self.show_overlay(Overlay::Sessions(view), subscription, window, cx);
    }
}
