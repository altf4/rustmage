use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REVEAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::EachRevealLibraryToHand {
                look: 5,
                kind_groups: [2, 4 | 8],
            },
            Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};

const BURY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
            2,
        ))],
    ),
    ..CardRules::EMPTY
};

fn select(game: &mut Game, card: CardId) {
    act(game, Action::SelectLibrary { card });
}

#[test]
fn remembered_private_tops_belong_to_the_players_who_witnessed_the_look() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &REVEAL), (Card::Shock, &BURY)]);
    let owner = Player::P0;
    let other = owner.other();
    for controlled_when_looking in [true, false] {
        let mut game = scenario(owner);
        while let Some(id) = game.top_library_card(owner) {
            game.move_object(id, Zone::Graveyard);
        }
        let forest = spawn(&mut game, owner, Card::Forest, Zone::Library);
        let top = game.object_ref(forest);
        if controlled_when_looking {
            game.schedule_player_control(owner, other, false);
            game.begin_player_control_turn();
        }
        let spell = spawn(&mut game, owner, Card::Divination, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::FinishLibrarySelection);
        act(&mut game, Action::FinishLibrarySelection);
        settle(&mut game);
        let known = |g: &Game, viewer| {
            g.observe(viewer).known_library_top[owner.index()]
                .as_ref()
                .map(|v| v.object)
        };
        assert_eq!(known(&game, owner), Some(top));
        assert_eq!(known(&game, other), controlled_when_looking.then_some(top));
        if !controlled_when_looking {
            game.schedule_player_control(owner, other, false);
        }
        // Cross the end of the controlled turn, or begin a later controlled
        // turn before its draw step, without changing the observed library.
        for next in [other, owner]
            .into_iter()
            .take(if controlled_when_looking { 1 } else { 2 })
        {
            game.state.step = Step::End;
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.state.active, next);
            assert_eq!(game.state.step, Step::Upkeep);
            assert_eq!(known(&game, owner), Some(top));
            assert_eq!(
                known(&game, other),
                controlled_when_looking.then_some(RevealedLibraryCard::FACE_ONLY)
            );
        }
        if !controlled_when_looking {
            assert_eq!(game.actor(), Some(other));
        }
        let caster = game.state.active;
        game.state.players[caster.index()].mana = [8; 6];
        let bear = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
        let bury = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        cast(&mut game, bury, Some(Target::Card(bear)));
        settle(&mut game);
        assert_eq!(
            game.state.players[owner.index()].library.as_slice(),
            [bear, forest]
        );
        assert_eq!(known(&game, owner), Some(top));
        assert_eq!(
            known(&game, other),
            controlled_when_looking.then_some(RevealedLibraryCard::FACE_ONLY)
        );
        let before_move = game.snapshot();
        game.move_object(forest, Zone::Hand);
        game.move_object(forest, Zone::Library);
        assert_ne!(game.object_ref(forest), top);
        assert_eq!(known(&game, owner), None);
        assert_eq!(known(&game, other), None);
        game.restore(&before_move).unwrap();
        assert_eq!(known(&game, owner), Some(top));
        assert_eq!(
            known(&game, other),
            controlled_when_looking.then_some(RevealedLibraryCard::FACE_ONLY)
        );
    }
}

#[test]
fn the_player_controlling_both_choices_sees_both_private_looks_before_committing_either() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &REVEAL)]);
    let active = Player::P0;
    let controller = active.other();
    let mut game = scenario(active);
    let first = [
        Card::Mountain,
        Card::Island,
        Card::Shock,
        Card::Forest,
        Card::GrizzlyBears,
    ]
    .map(|card| spawn(&mut game, active, card, Zone::Library));
    let second = [
        Card::Island,
        Card::Shock,
        Card::Swamp,
        Card::GoblinPiker,
        Card::Plains,
    ]
    .map(|card| spawn(&mut game, controller, card, Zone::Library));
    game.schedule_player_control(active, controller, false);
    game.begin_player_control_turn();
    let spell = spawn(&mut game, active, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let root = game.snapshot();
    for (owner, choosing, other) in [(active, first, second), (controller, second, first)] {
        assert_eq!(game.actor(), Some(controller));
        let view = game.observe(controller).library_selection.unwrap();
        assert_eq!(
            view.other_private_look
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>(),
            other.into_iter().rev().collect::<Vec<_>>()
        );
        assert_eq!(
            view.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
            choosing.into_iter().rev().collect::<Vec<_>>()
        );
        assert!(view.candidates.iter().all(|r| choosing.contains(&r.card)));
        let observed = game.observe(active);
        assert!(observed.actions.is_empty());
        let own = observed.library_selection.unwrap();
        assert!(own.other_private_look.is_empty());
        assert!(
            own.remaining
                .iter()
                .chain(&own.selected)
                .all(|o| o.owner == active)
        );
        reject(&mut game, Action::SelectLibrary { card: other[0] });
        if owner == active {
            select(&mut game, first[2]);
            assert!(game.observe(controller).revealed_library_batch.is_empty());
        } else {
            assert_eq!(
                game.observe(controller).revealed_library_batch[0].id,
                first[2]
            );
            select(&mut game, second[4]);
        }
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(first[2]).zone, Zone::Hand);
    assert_eq!(game.object_view(second[4]).zone, Zone::Hand);
    game.restore(&root).unwrap();
    act(&mut game, Action::FinishLibrarySelection);
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(first[2]).zone, Zone::Library);
    assert_eq!(game.object_view(second[4]).zone, Zone::Library);
}

#[test]
fn private_looks_are_simultaneous_and_earlier_reveals_are_public_before_either_hand_changes() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &REVEAL)]);
    let active = Player::P1;
    let caster = active.other();
    let mut game = scenario(active);
    let first = [
        Card::Mountain,
        Card::Forest,
        Card::Shock,
        Card::Divination,
        Card::GrizzlyBears,
    ]
    .map(|card| spawn(&mut game, active, card, Zone::Library));
    let second = [
        Card::Island,
        Card::Mountain,
        Card::Divination,
        Card::Shock,
        Card::GoblinPiker,
    ]
    .map(|card| spawn(&mut game, caster, card, Zone::Library));
    let spell = spawn(&mut game, caster, opt, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(active));
    for (seat, group) in [(active, first), (caster, second)] {
        let observation = game.observe(seat);
        assert!(
            observation
                .library_selection
                .as_ref()
                .unwrap()
                .simultaneous_look
        );
        assert_eq!(
            observation
                .library_selection
                .unwrap()
                .remaining
                .iter()
                .map(|v| v.id)
                .collect::<Vec<_>>(),
            group.into_iter().rev().collect::<Vec<_>>()
        );
        assert!(observation.revealed_library_batch.is_empty());
    }
    select(&mut game, first[2]);
    reject(&mut game, Action::SelectLibrary { card: first[3] });
    reject(&mut game, Action::SelectLibrary { card: second[1] });
    assert!(game.observe(caster).revealed_library_batch.is_empty());
    select(&mut game, first[0]);
    reject(&mut game, Action::SelectLibrary { card: first[1] });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.actor(), Some(caster));
    let before = game.snapshot();
    for card in [first[2], first[0]] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
        assert!(
            game.observe(caster)
                .revealed_library_batch
                .iter()
                .any(|v| v.id == card)
        );
    }
    assert_eq!(game.observe(caster).revealed_library_batch.len(), 2);
    for private in [first[1], first[3], first[4]] {
        assert!(game.observe(caster).objects.iter().all(|o| o.id != private));
    }
    select(&mut game, second[2]);
    assert_eq!(game.observe(caster).revealed_library_batch.len(), 2);
    assert_eq!(game.observe(active).revealed_library_batch.len(), 2);
    reject(&mut game, Action::SelectLibrary { card: second[3] });
    let action = Action::FinishLibrarySelection;
    let at = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(caster, indexed.revision(), at).unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    for (owner, selected, bottom) in [
        (
            active,
            vec![first[2], first[0]],
            vec![first[1], first[3], first[4]],
        ),
        (
            caster,
            vec![second[2]],
            vec![second[0], second[1], second[3], second[4]],
        ),
    ] {
        for card in selected {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert!(
                game.observe(owner.other())
                    .objects
                    .iter()
                    .any(|o| o.id == card)
            );
        }
        let library = &game.state.players[owner.index()].library;
        assert!(bottom.iter().all(|id| library[..bottom.len()].contains(id)));
        assert_eq!(game.state.players[owner.index()].life, 23);
    }
    indexed.restore(&before).unwrap();
    act(&mut indexed, Action::FinishLibrarySelection);
    assert_eq!(indexed.object_view(second[2]).zone, Zone::Library);
    assert!(
        second
            .iter()
            .all(|id| indexed.state.players[caster.index()].library[..5].contains(id))
    );
    assert_eq!(indexed.state.players[caster.index()].life, 23);
}

#[test]
fn two_spells_cannot_fill_two_slots_and_zero_reveals_still_give_each_player_life() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &REVEAL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let left = [
        Card::Divination,
        Card::Divination,
        Card::GrizzlyBears,
        Card::GrizzlyBears,
        Card::GrizzlyBears,
    ]
    .map(|card| spawn(&mut game, p, card, Zone::Library));
    let right =
        [Card::GrizzlyBears; 5].map(|card| spawn(&mut game, p.other(), card, Zone::Library));
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut branch = game.clone();
    select(&mut branch, left[0]);
    reject(&mut branch, Action::SelectLibrary { card: left[1] });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.actor(), Some(p.other()));
    for card in right {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::FinishLibrarySelection);
    for (owner, group) in [(p, left), (p.other(), right)] {
        assert!(
            group
                .iter()
                .all(|id| game.state.players[owner.index()].library[..5].contains(id))
        );
        assert_eq!(game.state.players[owner.index()].life, 23);
        assert!(
            group
                .iter()
                .all(|&id| game.object_view(id).zone == Zone::Library)
        );
    }
}
