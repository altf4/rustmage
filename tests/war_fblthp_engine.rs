//! The entrant's controller draws according to the exact physical zone or actual cast origin.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const SUBJECT: &str = "Bear Cub";
const ENTRY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawForOwnLibraryEntry {
                normal: 1,
                library: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ShuffleSourceIntoOwnerLibrary],
        },
    ],
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn fblthp_freezes_direct_library_origin_and_checks_whose_library_supplied_it() {
    let _rules = fixture_rules::activate(&[(named(SUBJECT), &ENTRY)]);
    for (controller, foreign) in [(Player::P0, false), (Player::P1, true)] {
        let mut game = scenario(controller);
        let owner = if foreign {
            controller.other()
        } else {
            controller
        };
        let subject = put(&mut game, owner, SUBJECT, Zone::Library);
        let mut move_to_battlefield = game.entry_move(subject, Zone::Battlefield, false);
        move_to_battlefield.controller = controller;
        game.stage_entries(vec![move_to_battlefield], None);
        game.advance_entries();
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.object_view(subject).controller, controller);
        let expected = if foreign { 1 } else { 2 };
        game.move_object(subject, Zone::Exile);
        settle(&mut game);
        assert_eq!(
            game.state.players[controller.index()].cards_drawn_this_turn,
            expected
        );
        assert_eq!(
            game.state.players[controller.other().index()].cards_drawn_this_turn,
            0
        );
    }
}

#[test]
fn fblthp_counts_a_real_library_cast_but_not_a_stack_copy_or_a_cast_after_exile() {
    let _rules =
        fixture_rules::activate(&[(named(SUBJECT), &ENTRY), (named("Quick Study"), &COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Augur of Autumn", Zone::Battlefield);
    put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let subject = put(&mut game, player, SUBJECT, Zone::Library);
    let copier = put(&mut game, player, "Quick Study", Zone::Hand);

    let mut exiled = game.clone();
    exiled.move_object(subject, Zone::Exile);
    exiled.grant_exile_play_permission(player, exiled.object_ref(subject), false);
    act(&mut exiled, Action::AnnounceExile { card: subject });
    pay(&mut exiled);
    settle(&mut exiled);
    assert_eq!(
        exiled.state.players[player.index()].cards_drawn_this_turn,
        1
    );

    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceLibraryTop { object, .. } if object.card == subject),
    );
    pay(&mut game);
    cast(&mut game, copier, Some(Target::Spell(subject)));
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn fblthp_shuffles_its_exact_permanent_into_its_owners_library_before_the_spell() {
    let _rules = fixture_rules::activate(&[(named(SUBJECT), &ENTRY)]);
    let owner = Player::P0;
    let caster = owner.other();
    let mut game = scenario(caster);
    let subject = put(&mut game, owner, SUBJECT, Zone::Battlefield);
    let growth = put(&mut game, caster, "Giant Growth", Zone::Hand);
    let old = game.object_ref(subject);
    game.change_controller(old, caster);
    cast(&mut game, growth, Some(Target::Card(subject)));
    assert_eq!(game.state.stack.len(), 2);
    let mut stale = game.clone();
    stale.move_object(subject, Zone::Exile);
    pass_pair(&mut stale);
    assert_eq!(stale.object_view(subject).zone, Zone::Exile);

    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_ne!(game.object_ref(subject), old);
    assert_eq!(game.object_view(subject).zone, Zone::Library);
    assert!(game.state.players[owner.index()].library.contains(&subject));
    assert!(
        !game.state.players[caster.index()]
            .library
            .contains(&subject)
    );
    settle(&mut game);
}
