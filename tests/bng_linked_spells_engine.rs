//! Spell names are evaluated against the exact exiles of one ability pair.
use crate::support::*;
use Player::{P0, P1};
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

use crate::forks;

const LINK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(3),
                result: LibraryExile::Link,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            TargetPlan::Single(TargetSpec::one(TargetRule::SpellNamedByLinkedExile)),
            &[Instruction::Counter],
        ),
    ],
    ..CardRules::EMPTY
};

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(g: &mut Game, card: CardId, ability: u16, target: Target) {
    act(g, activation(card, ability));
    forks::branch(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

#[test]
fn name_target_keeps_the_sacrificed_sources_link_and_rechecks_the_exile() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LINK)]);
    for player in [P0, P1] {
        let mut g = scenario(P0);
        let first = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
        let exiled = put(&mut g, player, "Shock", Zone::Library);
        let n = g.state.players[player.index()].library.len();
        activate(&mut g, first, 0, Target::Player(player));
        pair(&mut g);
        assert_eq!(g.state.players[player.index()].library.len(), n - 3);
        assert_eq!(g.object_view(exiled).zone, Zone::Exile);
        for seat in [P0, P1] {
            assert!(
                g.observe(seat)
                    .objects
                    .iter()
                    .any(|o| o.id == exiled && o.zone == Zone::Exile)
            );
        }
        let other = put(&mut g, P0, "Opt", Zone::Hand);
        cast(&mut g, other, None);
        reject(&mut g, activation(first, 1));
        let shock = put(&mut g, P0, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Player(P1)));
        reject(&mut g, activation(second, 1));
        let mut blinked = g.clone();
        blinked.move_object(first, Zone::Exile);
        blinked.move_object(first, Zone::Battlefield);
        reject(&mut blinked, activation(first, 1));
        activate(&mut g, first, 1, Target::Spell(shock));
        assert_eq!(g.object_view(first).zone, Zone::Graveyard);
        let mut removed = g.clone();
        removed.move_object(exiled, Zone::Hand);
        removed.move_object(exiled, Zone::Exile);
        pair(&mut removed);
        assert_eq!(removed.object_view(shock).zone, Zone::Stack);
        pair(&mut g);
        assert_eq!(g.object_view(shock).zone, Zone::Graveyard);
        assert_eq!(g.object_view(other).zone, Zone::Stack);
    }
}

#[test]
fn short_library_and_departed_source_still_exile_without_relinking() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LINK)]);
    let mut g = scenario(P0);
    while let Some(&id) = g.state.players[1].library.last() {
        g.move_object(id, Zone::Graveyard);
    }
    let first = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    let exiled = put(&mut g, P1, "Shock", Zone::Library);
    activate(&mut g, first, 0, Target::Player(P1));
    g.move_object(first, Zone::Exile);
    g.move_object(first, Zone::Battlefield);
    pair(&mut g);
    assert_eq!(g.object_view(exiled).zone, Zone::Exile);
    assert!(g.state.players[1].library.is_empty());
    let shock = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(P1)));
    reject(&mut g, activation(first, 1));
}

#[test]
fn a_split_card_has_both_names_in_exile_but_an_adventure_has_only_its_front_name() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LINK)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, P1, "Fire // Ice", Zone::Library);
    put(&mut g, P1, "Bonecrusher Giant", Zone::Library);
    activate(&mut g, source, 0, Target::Player(P1));
    pair(&mut g);
    let giant = put(&mut g, P0, "Bonecrusher Giant", Zone::Hand);
    let mut creature = g.clone();
    cast(&mut creature, giant, None);
    activate(&mut creature, source, 1, Target::Spell(giant));
    pair(&mut creature);
    assert_eq!(creature.object_view(giant).zone, Zone::Graveyard);

    act(&mut g, Action::AnnounceAdventure { card: giant });
    forks::aim(&mut g, Target::Player(P1));
    pay(&mut g);
    reject(&mut g, activation(source, 1));
    let land = put(&mut g, P1, "Island", Zone::Battlefield);
    let split = put(&mut g, P0, "Fire // Ice", Zone::Hand);
    act(
        &mut g,
        Action::AnnounceSplit {
            card: split,
            half: SplitHalf::Right,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    forks::aim(&mut g, Target::Card(land));
    pay(&mut g);
    activate(&mut g, source, 1, Target::Spell(split));
    pair(&mut g);
    assert_eq!(g.object_view(split).zone, Zone::Graveyard);
    assert_eq!(g.object_view(giant).zone, Zone::Stack);
}

#[test]
fn the_linked_name_can_counter_a_spell_copy_without_countering_the_original() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LINK)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, P1, "Shock", Zone::Library);
    activate(&mut g, source, 0, Target::Player(P1));
    pair(&mut g);
    let double = put(&mut g, P0, "Doublecast", Zone::Hand);
    cast(&mut g, double, None);
    pair(&mut g);
    let shock = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(P1)));
    pair(&mut g);
    act(&mut g, Action::FinishStackTargets);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let serial = copy.id;
    activate(&mut g, source, 1, Target::Stack(serial));
    pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(shock).zone, Zone::Stack);
    pair(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}
