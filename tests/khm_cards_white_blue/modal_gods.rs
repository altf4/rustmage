use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};
fn face_card(g: &mut Game, p: Player, id: u16) -> CardId {
    let physical = Card::from_catalogue_id(id);
    assert!(physical.is_supported());
    spawn(g, p, physical, Zone::Hand)
}
fn back(g: &mut Game, id: CardId) {
    act(g, Action::AnnounceBack { card: id });
    pay(g);
    settle(g);
}
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn activate(id: CardId) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn two(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn next_main(g: &mut Game, p: Player) {
    let turn = g.state.turn;
    until(g, |g| {
        g.state.turn > turn
            && g.state.active == p
            && g.state.step == Step::Main1
            && g.state.pending == Pending::Priority
    });
}
#[test]
fn either_halvar_face_can_resolve_and_the_same_equipment_moves_between_eligible_wearers_at_combat()
{
    let p = Player::P1;
    let mut g = scenario(p);
    let god = face_card(&mut g, p, 9002);
    cast(&mut g, god, None);
    settle(&mut g);
    let gear = face_card(&mut g, p, 9002);
    back(&mut g, gear);
    assert_eq!(g.object_view(gear).card, Card::from_catalogue_id(9003));
    let first = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    act(&mut g, activate(gear));
    act(&mut g, target(first));
    pay(&mut g);
    settle(&mut g);
    let granted = Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE);
    assert!(g.object_view(first).keywords.contains(granted));
    assert_eq!(stats(&g, first), (4, 2));
    until(&mut g, |g| g.legal_actions().contains(&target(gear)));
    act(&mut g, target(gear));
    act(&mut g, target(second));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    two(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(
        decline.object_view(gear).attached_to,
        Some(decline.object_ref(first))
    );
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(second)));
    assert_eq!(stats(&g, second), (5, 3));
    assert!(g.object_view(second).keywords.contains(granted));
    assert!(
        !g.object_view(first)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 1];
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, kill, Some(Target::Card(second)));
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert!(g.object_view(gear).attached_to.is_none());
}
#[test]
fn reidane_checks_opposing_land_and_spell_characteristics_and_valkmira_taxes_a_real_damage_spell() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let god = face_card(&mut g, p, 9009);
    cast(&mut g, god, None);
    settle(&mut g);
    assert!(
        g.object_view(god)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let ours = put(&mut g, p, "Snow-Covered Island", Zone::Hand);
    act(&mut g, Action::PlayLand { card: ours });
    assert!(!g.object_view(ours).tapped);
    next_main(&mut g, q);
    let land = put(&mut g, q, "Snow-Covered Island", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    assert!(g.object_view(land).tapped);
    let wrath = put(&mut g, q, "Doomskar", Zone::Hand);
    let giant = put(&mut g, q, "Hill Giant", Zone::Hand);
    g.state.players[q.index()].mana = [2, 0, 0, 0, 0, 3];
    reject(&mut g, Action::AnnounceCast { card: wrath });
    let mut unaffected = g.clone();
    unaffected.state.players[q.index()].mana = [0, 0, 0, 1, 0, 3];
    cast(&mut unaffected, giant, None);
    settle(&mut unaffected);
    assert_eq!(unaffected.object_view(giant).zone, Zone::Battlefield);
    g.state.players[q.index()].mana[5] = 5;
    cast(&mut g, wrath, None);
    settle(&mut g);
    assert_eq!(g.object_view(god).zone, Zone::Graveyard);
    let mut g = scenario(p);
    let shield = face_card(&mut g, p, 9009);
    back(&mut g, shield);
    assert_eq!(g.object_view(shield).card, Card::from_catalogue_id(9010));
    for permanent in [false, true] {
        let mut branch = g.clone();
        let bear = put(&mut branch, p, "Grizzly Bears", Zone::Battlefield);
        let bolt = put(&mut branch, q, "Shock", Zone::Hand);
        act(&mut branch, Action::Pass);
        cast(
            &mut branch,
            bolt,
            Some(if permanent {
                Target::Card(bear)
            } else {
                Target::Player(p)
            }),
        );
        until(&mut branch, |g| {
            g.legal_actions().contains(&Action::DeclineResolutionMana)
        });
        assert_eq!(branch.actor(), Some(q));
        let mut countered = branch.clone();
        act(&mut countered, Action::DeclineResolutionMana);
        settle(&mut countered);
        assert_eq!(
            (
                countered.state.players[p.index()].life,
                countered.object_view(bear).damage
            ),
            (20, 0)
        );
        choose(&mut branch, |a| {
            matches!(a, Action::PayResolutionMana { .. })
        });
        settle(&mut branch);
        assert_eq!(
            (
                branch.state.players[p.index()].life,
                branch.object_view(bear).damage
            ),
            if permanent { (20, 1) } else { (19, 0) }
        );
    }
}
#[test]
fn alrund_counts_hand_and_foretold_cards_and_hakka_returns_the_physical_card_after_combat_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let god = face_card(&mut g, p, 9029);
    let omen = put(&mut g, p, "Augury Raven", Zone::Hand);
    let spare = put(&mut g, p, "Plains", Zone::Hand);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(stats(&g, god), (3, 3));
    let exact = g.object_ref(omen);
    act(&mut g, Action::AnnounceForetell { object: exact });
    act(
        &mut g,
        Action::PayForetell {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(stats(&g, god), (3, 3));
    act(&mut g, Action::PlayLand { card: spare });
    assert_eq!(stats(&g, god), (2, 2));
    let found = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let left = put(&mut g, p, "Opt", Zone::Library);
    let choose = Action::ChooseResolutionCardType {
        card_type: CardTypeChoice::Creature,
    };
    until(&mut g, |g| g.legal_actions().contains(&choose));
    act(&mut g, choose);
    assert!(g.observe(p.other()).library_selection.unwrap().public);
    reject(&mut g, Action::SelectLibrary { card: left });
    act(&mut g, Action::SelectLibrary { card: found });
    act(&mut g, Action::FinishLibrarySelection);
    act(&mut g, Action::OrderLibraryBottom { card: left });
    settle(&mut g);
    assert_eq!(g.object_view(found).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].library.first(), Some(&left));
    assert_eq!(stats(&g, god), (3, 3));
    let mut g = scenario(p);
    let raven = face_card(&mut g, p, 9029);
    back(&mut g, raven);
    assert_eq!(g.object_view(raven).card, Card::from_catalogue_id(9030));
    assert!(g.object_view(raven).keywords.contains(Keywords::FLYING));
    next_main(&mut g, p);
    until(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: raven });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| g.observe(p).library_choice.is_some());
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(raven).zone, Zone::Hand);
    assert_eq!(g.object_view(raven).card, Card::from_catalogue_id(9029));
    let cards = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(cards.len(), 2);
    for card in cards {
        act(
            &mut g,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            },
        );
    }
    settle(&mut g);
}
#[test]
fn cosima_counts_land_entries_in_exile_and_the_recrewed_omenkeel_grants_only_land_plays() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let god = face_card(&mut g, p, 9039);
    cast(&mut g, god, None);
    settle(&mut g);
    let yes = Action::ChooseOptional { accept: true };
    until(&mut g, |g| g.legal_actions().contains(&yes));
    let mut stay = g.clone();
    act(&mut stay, Action::ChooseOptional { accept: false });
    settle(&mut stay);
    assert_eq!(stay.object_view(god).zone, Zone::Battlefield);
    act(&mut g, yes);
    settle(&mut g);
    assert_eq!(g.object_view(god).zone, Zone::Exile);
    until(&mut g, |g| {
        g.state.step == Step::Main1 && g.state.pending == Pending::Priority
    });
    let land = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    two(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.counter_count(god, CounterKind::Voyage), 1);
    next_main(&mut g, p);
    let land = put(&mut g, p, "Island", Zone::Hand);
    let before = g.state.players[p.index()].library.len();
    act(&mut g, Action::PlayLand { card: land });
    two(&mut g);
    act(&mut g, Action::ChooseOptional { accept: false });
    settle(&mut g);
    assert_eq!(g.object_view(god).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(god, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[p.index()].library.len(), before - 1);
    let mut g = scenario(p);
    let boat = face_card(&mut g, p, 9039);
    back(&mut g, boat);
    assert_eq!(g.object_view(boat).card, Card::from_catalogue_id(9040));
    let rider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    next_main(&mut g, p);
    let island = put(&mut g, q, "Island", Zone::Library);
    let spell = put(&mut g, q, "Opt", Zone::Library);
    let forest = put(&mut g, q, "Forest", Zone::Library);
    act(&mut g, activate(boat));
    let r = g.object_ref(rider);
    act(&mut g, Action::ChooseCrewer { object: r });
    act(&mut g, Action::FinishCrew);
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut g);
    }
    settle(&mut g);
    assert_eq!(stats(&g, boat), (3, 3));
    until(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: boat });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| {
        g.state.step == Step::Main2 && g.state.pending == Pending::Priority
    });
    for id in [island, spell, forest] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    reject(&mut g, Action::AnnounceCast { card: spell });
    assert!(
        g.legal_actions()
            .contains(&Action::PlayLand { card: island })
    );
    act(&mut g, Action::PlayLand { card: forest });
    reject(&mut g, Action::PlayLand { card: island });
    assert_eq!(g.object_view(forest).controller, p);
}
