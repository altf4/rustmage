//! Exact targeting and private observations for activated abilities.
use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn start(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn activate(g: &mut Game, card: CardId, target: Option<Target>) {
    apply_raw_and_index(g, start(card));
    if let Some(t) = target {
        choose_targets(g, &[t]);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn snow_swamp_is_checked_when_the_damage_resolves() {
    for snow in [false, true] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Gangrenous Zombies", Zone::Battlefield);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        put(&mut g, P, "Snow-Covered Island", Zone::Battlefield);
        put(&mut g, P, "Swamp", Zone::Battlefield);
        put(&mut g, Q, "Snow-Covered Swamp", Zone::Battlefield);
        activate(&mut g, card, None);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        if snow {
            put(&mut g, P, "Snow-Covered Swamp", Zone::Battlefield);
            put(&mut g, P, "Snow-Covered Swamp", Zone::Battlefield);
        }
        settle(&mut g);
        for target in [ally, enemy] {
            assert_eq!(g.object_view(target).damage, if snow { 2 } else { 1 });
        }
        for player in &g.state.players {
            assert_eq!(player.life, if snow { 18 } else { 19 });
        }
    }
}
#[test]
fn guardian_can_counter_only_a_spell_aimed_at_your_creature() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let guardian = put(&mut g, Q, "Hydromorph Guardian", Zone::Battlefield);
        let victim = put(&mut g, owner, "Grizzly Bears", Zone::Battlefield);
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(victim)));
        act(&mut g, Action::Pass);
        g.state.players[1].mana = [0, 1, 0, 0, 0, 0];
        if owner == P {
            reject(&mut g, start(guardian));
            continue;
        }
        activate(&mut g, guardian, Some(Target::Spell(shock)));
        assert_eq!(g.object_view(guardian).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
        assert_eq!(g.object_view(shock).zone, Zone::Graveyard);
        assert_eq!(g.state.players[1].mana, [0; 6]);
    }
}
#[test]
fn sniper_taps_the_damaged_creature_for_one_untap() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Matsu-Tribe Sniper", Zone::Battlefield);
    let ground = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, start(card));
    let flier = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    apply_raw_and_index(&mut g, start(card));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    choose_targets(&mut g, &[Target::Card(flier)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert_eq!(g.object_view(flier).damage, 1);
    assert!(g.object_view(flier).tapped && g.object_view(card).tapped);
    for expected in [true, true, false] {
        g.state.step = Step::End;
        passes(&mut g);
        assert_eq!(g.object_view(flier).tapped, expected);
    }
}
#[test]
fn discard_for_a_one_turn_attack_lock() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Netter en-Dal", Zone::Battlefield);
    let unit = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, start(card));
    let fuel = put(&mut g, P, "Island", Zone::Hand);
    apply_raw_and_index(&mut g, start(card));
    choose_targets(&mut g, &[Target::Card(unit)]);
    let object = g.object_ref(fuel);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.object_view(card).tapped);
    assert!(g.combat_restricted(unit, true));
    assert!(!g.combat_restricted(unit, false));
    g.state.step = Step::End;
    passes(&mut g);
    assert!(!g.combat_restricted(unit, true));
}
#[test]
fn spy_sees_three_cards_in_order_without_revealing_or_moving_them() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Orcish Spy", Zone::Battlefield);
        let ids =
            ["Plains", "Island", "Swamp", "Mountain"].map(|n| put(&mut g, owner, n, Zone::Library));
        let before = g.state.players[owner.index()].library.clone();
        activate(&mut g, card, Some(Target::Player(owner)));
        passes(&mut g);
        let look = g.observe(P).library_selection.unwrap();
        assert_eq!(
            look.remaining
                .iter()
                .map(|v| v.reference)
                .collect::<Vec<_>>(),
            [ids[3], ids[2], ids[1]].map(|id| g.object_ref(id))
        );
        assert!(look.candidates.is_empty());
        assert!(g.observe(Q).library_selection.is_none());
        reject(&mut g, Action::SelectLibrary { card: ids[3] });
        apply_raw_and_index(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        assert_eq!(g.state.players[owner.index()].library, before);
        assert_eq!(g.visible_library_top(P, owner), Some(g.object_ref(ids[3])));
        assert_eq!(g.visible_library_top(Q, owner), None);
    }
}
#[test]
fn surgeon_must_choose_a_card_including_a_land() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Thrull Surgeon", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Hand);
    let other = put(&mut g, Q, "Shock", Zone::Hand);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 1];
    g.state.step = Step::End;
    reject(&mut g, start(card));
    g.state.step = Step::Main1;
    activate(&mut g, card, Some(Target::Player(Q)));
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    passes(&mut g);
    let view = g.observe(P).hand_choice.unwrap();
    assert_eq!(view.kind, HandChoiceKind::LookDiscard);
    assert_eq!(view.inspected_cards.unwrap().len(), 2);
    assert!(!view.optional);
    assert!(g.observe(Q).hand_choice.is_none());
    reject(&mut g, Action::ChooseHandCard { object: None });
    let object = Some(g.object_ref(land));
    apply_raw_and_index(&mut g, Action::ChooseHandCard { object });
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
}
