use super::page_binding;
use crate::commands::CommandId;
use crate::page::Page;
use crate::routes::NavigateToPage;

fn slot(id: CommandId) -> Option<usize> {
    page_binding(id).map(|NavigateToPage(slot)| slot)
}

#[test]
fn page_binding_uses_sidebar_slot_order() {
    let leading = [
        (CommandId::OpenHome, true),
        (CommandId::OpenForm, cfg!(feature = "form")),
        (CommandId::OpenSettings, true),
        (
            CommandId::OpenNotifications,
            cfg!(feature = "notifications"),
        ),
        (CommandId::OpenDiagnostics, cfg!(feature = "diagnostics")),
    ];
    let mut next = 0;
    for (id, present) in leading {
        assert_eq!(slot(id), present.then_some(next), "{id:?}");
        next += usize::from(present);
    }
    let error_playground = 1;
    let about = next
        + usize::from(cfg!(feature = "query"))
        + usize::from(cfg!(feature = "query-devtools"))
        + error_playground;
    assert_eq!(slot(CommandId::OpenAbout), Some(about));
}

#[test]
fn page_binding_skips_slots_past_nine_and_non_page_commands() {
    for (id, page) in [
        (CommandId::OpenSystemControls, Page::SystemControls),
        (CommandId::SignIn, Page::SignIn),
        (CommandId::OpenDesktopWidgets, Page::DesktopWidgets),
    ] {
        let position = Page::all().iter().position(|candidate| *candidate == page);
        assert_eq!(slot(id), position.filter(|at| *at < 9), "{id:?}");
        if cfg!(feature = "full") {
            assert_eq!(slot(id), None, "{id:?}");
        }
    }
    assert_eq!(slot(CommandId::Undo), None);
}
