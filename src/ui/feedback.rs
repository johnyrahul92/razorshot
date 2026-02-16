use gtk4::prelude::*;

pub fn show_error(window: Option<&gtk4::Window>, title: &str, detail: &str) {
    log::error!("{title}: {detail}");
    let builder = gtk4::MessageDialog::builder()
        .modal(true)
        .message_type(gtk4::MessageType::Error)
        .buttons(gtk4::ButtonsType::Ok)
        .text(title)
        .secondary_text(detail);
    let dialog = if let Some(w) = window {
        builder.transient_for(w).build()
    } else {
        builder.build()
    };
    dialog.connect_response(|d, _| d.close());
    dialog.show();
}
