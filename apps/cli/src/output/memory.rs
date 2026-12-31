use folio_application::{Crystal, Linked, Pinned, Proposal};
use folio_domain::flags::Flag;

use super::{emit, is_json};
use crate::present::memory::{
    CrystalView, FlagView, LinkView, PinView, ProposalView, TransferView,
};
use crate::transfer::Imported;

fn rows<T: serde::Serialize>(views: &[T], empty: &str, line: impl Fn(&T) -> String) {
    if is_json() {
        emit(&views);
        return;
    }
    if views.is_empty() {
        println!("{empty}");
    }
    for view in views {
        println!("{}", line(view));
    }
}

pub fn flags(found: &[Flag]) {
    let views: Vec<FlagView> = found.iter().map(FlagView::from).collect();
    rows(&views, "no flags", |flag| {
        format!(
            "{}  {} {}  {}",
            flag.kind, flag.record, flag.slug, flag.reason
        )
    });
}

pub fn links(found: &[Linked]) {
    let views: Vec<LinkView> = found.iter().map(LinkView::from).collect();
    rows(&views, "no links", |link| {
        format!("{} {} {}  {}", link.from, link.kind, link.to, link.reason)
    });
}

pub fn proposals(found: &[Proposal], applied: bool) {
    let views: Vec<ProposalView> = found
        .iter()
        .map(|proposal| ProposalView::new(proposal, applied))
        .collect();
    rows(&views, "no candidates", |proposal| {
        format!(
            "{}  {}  [{}]  {}",
            proposal.state, proposal.kind, proposal.attribution, proposal.title
        )
    });
    if !applied && !is_json() {
        println!("nothing written; run again with --apply");
    }
}

pub fn crystals(found: &[Crystal]) {
    let views: Vec<CrystalView> = found.iter().map(CrystalView::from).collect();
    rows(&views, "no crystals", |crystal| {
        let stale = if crystal.stale { ", stale" } else { "" };
        format!(
            "{}  {}\n  {}{stale}, {} sources",
            crystal.slug, crystal.title, crystal.state, crystal.sources
        )
    });
}

pub fn pins(items: &[Pinned]) {
    let views: Vec<PinView> = items.iter().map(PinView::from).collect();
    rows(&views, "no pins", |pin| {
        format!("{}  {}  {}", pin.kind, pin.slug, pin.title)
    });
}

pub fn exported(project: &str, files: usize) {
    transferred(&TransferView {
        action: "exported",
        project,
        files,
        held_rules: &[],
    });
}

pub fn imported(imported: &Imported) {
    transferred(&TransferView {
        action: "imported",
        project: &imported.project,
        files: imported.files,
        held_rules: &imported.held_rules,
    });
}

fn transferred(view: &TransferView) {
    if is_json() {
        emit(view);
        return;
    }
    println!("{} {}, {} files", view.action, view.project, view.files);
    if view.held_rules.is_empty() {
        return;
    }
    println!("held rules, not in use until you accept them:");
    for rule in view.held_rules {
        println!("- {rule}: folio rule accept {rule} -p {}", view.project);
    }
}
