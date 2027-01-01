//! A resolution replacement created by an earlier ability, consumed at cast.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[Instruction::ReturnNextHandInstantSorceryOnResolution],
    )],
    ..CardRules::EMPTY
};
const REBOUND: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(1)]),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn grant(game: &mut Game, source: CardId) {
    choose(
        game,
        |a| matches!(a, Action::Activate { card, ability: 0, .. } if *card == source),
    );
    settle(game);
}
fn waiting(game: &Game, player: Player) -> bool {
    game.player_cast_grants_view(player.index())
        .is_some_and(|row| row.next_hand_instant_sorcery_return)
}
fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn both_grants_apply_to_one_committed_hand_cast_even_if_spell_control_changes() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    grant(&mut game, source);
    grant(&mut game, source);
    game.move_object(source, Zone::Graveyard);
    let flashback = put(&mut game, player, "Think Twice", Zone::Graveyard);
    act(&mut game, Action::AnnounceFlashback { card: flashback });
    pay(&mut game);
    settle(&mut game);
    assert!(waiting(&game, player));
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    let opposing = put(&mut game, player.other(), "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, opposing, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    assert!(waiting(&game, player));
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(player.other())));
    assert_eq!(game.state.stack.len(), 1);
    assert!(
        game.state.stack[0]
            .cast
            .unwrap()
            .return_to_hand_on_resolution
    );
    assert!(!waiting(&game, player));
    game.change_controller(game.object_ref(spell), player.other());
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.object_view(spell).owner, player);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(spell))
    );
    cast(&mut game, spell, Some(Target::Player(player.other())));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn countered_and_fully_illegal_spells_consume_the_grant_without_returning() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        grant(&mut game, source);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        let target = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        cast(&mut game, spell, Some(Target::Card(target)));
        let mut illegal = game.clone();
        illegal.move_object(target, Zone::Hand);
        settle(&mut illegal);
        assert_eq!(illegal.object_view(spell).zone, Zone::Graveyard);
        assert!(!waiting(&illegal, player));
        let counter = put(&mut game, player.other(), "Negate", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert!(!waiting(&game, player));
    }
}

#[test]
fn copies_do_not_inherit_the_return_and_unused_grants_expire_at_cleanup() {
    let copy = Card::from_name("Quick Study").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER), (copy, &COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    grant(&mut game, source);
    let mut unused = game.clone();
    unused.state.step = Step::End;
    passes(&mut unused);
    assert_eq!(unused.state.active, player.other());
    assert!(!waiting(&unused, player));

    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let copier = spawn(&mut game, player, copy, Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(player.other())));
    cast(&mut game, copier, Some(Target::Spell(spell)));
    passes(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert!(!copy.cast.unwrap().return_to_hand_on_resolution);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.object_view(copier).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.other().index()].life, 16);
}

#[test]
fn only_the_chosen_resolution_replacement_runs_and_replays_after_restore() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER), (spell, &REBOUND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    grant(&mut game, source);
    let card = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, card, None);
    passes(&mut game);
    assert!(
        game.observe(player.other())
            .zone_replacement_choice
            .is_none()
    );
    let saved = game.snapshot();
    reject(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    for (effect, destination) in [
        (ZoneReplacementKind::ReturnToHandOnResolution, Zone::Hand),
        (ZoneReplacementKind::Rebound, Zone::Exile),
    ] {
        game.restore(&saved).unwrap();
        let action = Action::ChooseZoneReplacement { effect };
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, destination);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(
            game.observe(player)
                .delayed_steps
                .is_some_and(|steps| !steps.is_empty()),
            destination == Zone::Exile
        );
    }
}
