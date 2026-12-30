//! Hidden library destinations preserve exact identities across full and short windows.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DIVIDE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::OneToBottomThenExileLastToPlay,
            },
        ))],
    ),
    ..CardRules::EMPTY
};

fn start(g: &mut Game, p: Player) {
    let spell = put(g, p, "Opt", Zone::Hand);
    cast(g, spell, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn send(g: &mut Game, card: Option<CardId>) {
    if let Some(card) = card {
        act(g, Action::SelectLibrary { card });
    }
    act(g, Action::FinishLibrarySelection);
}
#[test]
fn three_cards_have_distinct_private_destinations_and_exact_paid_play() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DIVIDE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let unseen = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let spell = put(&mut g, p, "Divination", Zone::Library);
    let land = put(&mut g, p, "Mountain", Zone::Library);
    let foe = put(&mut g, p, "Hill Giant", Zone::Library);
    start(&mut g, p);
    assert_eq!(g.observe(p).library_selection.unwrap().destination, "hand");
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: unseen });
    reject(&mut g, Action::FinishLibrarySelection);
    let before = g.snapshot();
    send(&mut g, Some(foe));
    assert_eq!(g.object_view(foe).zone, Zone::Hand);
    assert!(!g.observe(p.other()).known_hand.contains(&g.object_ref(foe)));
    assert_eq!(
        g.observe(p).library_selection.unwrap().destination,
        "bottom"
    );
    reject(&mut g, Action::SelectLibrary { card: foe });
    reject(&mut g, Action::FinishLibrarySelection);
    let mut spell_branch = g.clone();
    send(&mut spell_branch, Some(land));
    assert_eq!(spell_branch.state.players[p.index()].library[0], land);
    assert_eq!(spell_branch.object_view(spell).zone, Zone::Exile);
    assert!(
        spell_branch
            .observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == spell)
    );
    assert!(
        spell_branch
            .observe(p.other())
            .objects
            .iter()
            .all(|o| o.id != land && o.id != foe)
    );
    let allowed = Action::AnnounceExile { card: spell };
    let mut broke = spell_branch.clone();
    broke.state.players[p.index()].mana = [0; 6];
    reject(&mut broke, allowed.clone());
    act(&mut spell_branch, allowed);
    pay(&mut spell_branch);
    settle(&mut spell_branch);
    assert_eq!(spell_branch.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(
        spell_branch.state.players[p.index()].cards_drawn_this_turn,
        2
    );
    let finish = Action::FinishLibrarySelection;
    act(&mut g, Action::SelectLibrary { card: spell });
    let index = g
        .legal_actions()
        .iter()
        .position(|action| *action == finish)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, finish);
    assert_eq!(indexed.snapshot(), g.snapshot());
    let mut used = g.clone();
    used.state.land_played = true;
    reject(&mut used, Action::PlayLand { card: land });
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(!expired.can_play_exiled(p, land));
    act(&mut g, Action::PlayLand { card: land });
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert!(g.state.land_played);
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed
            .observe(p)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        3
    );
}
#[test]
fn one_or_two_looked_cards_can_fill_any_distinct_available_destinations() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DIVIDE)]);
    let p = Player::P1;
    for count in 0..=2 {
        let mut root = scenario(p);
        for id in root.state.players[p.index()].library.clone() {
            root.move_object(id, Zone::Exile);
        }
        let cards: Vec<_> = (0..count)
            .map(|_| put(&mut root, p, "Grizzly Bears", Zone::Library))
            .collect();
        start(&mut root, p);
        if count == 0 {
            assert!(root.observe(p).library_selection.is_none());
            continue;
        }
        for hand in [None, Some(cards[0])] {
            let mut branch = root.clone();
            send(&mut branch, hand);
            let others: Vec<_> = cards
                .iter()
                .copied()
                .filter(|id| Some(*id) != hand)
                .collect();
            if others.is_empty() {
                assert!(branch.observe(p).library_selection.is_none());
                continue;
            }
            for bottom in [None, Some(others[0])] {
                let mut g = branch.clone();
                if bottom.is_none() && others.len() == 2 {
                    reject(&mut g, Action::FinishLibrarySelection);
                    continue;
                }
                send(&mut g, bottom);
                for &id in &cards {
                    let expected = if Some(id) == hand {
                        Zone::Hand
                    } else if Some(id) == bottom {
                        Zone::Library
                    } else {
                        Zone::Exile
                    };
                    assert_eq!(g.object_view(id).zone, expected);
                    assert_eq!(g.can_play_exiled(p, id), expected == Zone::Exile);
                }
            }
        }
    }
}
