#[derive(Debug, Clone, Copy)]
pub enum UiRequest {
    CreateGem,
    RingRail,
    Prong,
    Pave,
    Settings,
}

pub fn handle(request: UiRequest) {
    match request {
        UiRequest::CreateGem => {
            println!("[Lamynus UI] CreateGem");
        }

        UiRequest::RingRail => {
            println!("[Lamynus UI] RingRail");
        }

        UiRequest::Prong => {
            println!("[Lamynus UI] Prong");
        }

        UiRequest::Pave => {
            println!("[Lamynus UI] Pave");
        }

        UiRequest::Settings => {
            println!("[Lamynus UI] Settings");
        }
    }
}
