//! Departure receipts and library order shared by the five WAR Gods.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const RETURN: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
        subject: DepartureSubject::SelfOnly,
        destinations: &[Zone::Graveyard, Zone::Exile],
        ..DepartureRule::ANY
    }),
    targets: TargetPlan::NONE,
    program: &[
        Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
        Instruction::PutDepartedSourceNthFromTop(3),
    ],
};
const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[RETURN],
    ..CardRules::EMPTY
};
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::Exile]),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn move_with_spell(game: &mut Game, caster: Player, source: CardId, name: &str) {
    let spell = put(game, caster, name, Zone::Hand);
    cast(game, spell, Some(Target::Card(source)));
    pass_pair(game);
}

fn shorten_library(game: &mut Game, player: Player, remaining: usize) -> Vec<CardId> {
    while game.state.players[player.index()].library.len() > remaining {
        let id = game.state.players[player.index()].library[0];
        game.move_object(id, Zone::Exile);
    }
    game.state.players[player.index()].library.to_vec()
}

#[test]
fn the_departure_controller_may_put_the_exact_card_third_in_its_owners_library() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE), (Card::Shock, &EXILE)]);
    for owner in [Player::P0, Player::P1] {
        for (spell, replace, departure_zone) in [
            ("Murder", false, Zone::Graveyard),
            ("Shock", false, Zone::Exile),
            ("Murder", true, Zone::Exile),
        ] {
            for library_len in [0, 1, 2, 5] {
                let controller = owner.other();
                let mut game = scenario(owner);
                let original = shorten_library(&mut game, owner, library_len);
                let controller_library = game.state.players[controller.index()].library.clone();
                let source = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
                let source_before = game.object_ref(source);
                game.record_control(source_before, controller, None);
                if replace {
                    put(&mut game, owner, "Rest in Peace", Zone::Battlefield);
                }
                move_with_spell(&mut game, owner, source, spell);
                let trigger = game.state.stack.last().unwrap();
                assert_eq!(trigger.controller, controller);
                let departure = trigger.source_move.as_ref().unwrap();
                assert_eq!(departure.before, source_before);
                assert_eq!(departure.after, game.object_ref(source));
                assert_eq!(departure.destination, departure_zone);
                pass_pair(&mut game);
                assert_eq!(game.actor(), Some(controller));
                let before = game.snapshot();
                let mut declined = game.clone();
                act(&mut declined, Action::ChooseOptional { accept: false });
                assert_eq!(declined.object_view(source).zone, departure_zone);
                assert_eq!(
                    declined.state.players[owner.index()].library.as_slice(),
                    original
                );

                let action = Action::ChooseOptional { accept: true };
                let index = game
                    .legal_actions()
                    .iter()
                    .position(|candidate| *candidate == action)
                    .unwrap();
                let mut indexed = game.clone();
                indexed
                    .apply_index(controller, indexed.revision(), index)
                    .unwrap();
                act(&mut game, action.clone());
                assert_eq!(indexed.snapshot(), game.snapshot());
                indexed.restore(&before).unwrap();
                act(&mut indexed, action);
                assert_eq!(indexed.snapshot(), game.snapshot());
                let mut expected = original;
                expected.insert(library_len.saturating_sub(2), source);
                assert_eq!(
                    game.state.players[owner.index()].library.as_slice(),
                    expected
                );
                assert_eq!(
                    game.state.players[controller.index()].library,
                    controller_library
                );
                assert_eq!(game.object_view(source).zone, Zone::Library);
            }
        }
    }
}

#[test]
fn the_trigger_skips_tuck_after_blink_or_same_zone_reexile() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE), (Card::Shock, &EXILE)]);
    let player = Player::P0;
    for (spell, expected) in [
        ("Flicker of Fate", Zone::Battlefield),
        ("Shock", Zone::Exile),
    ] {
        let mut game = scenario(player);
        let original = game.state.players[player.index()].library.clone();
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        move_with_spell(&mut game, player, source, spell);
        let old_receipt = game
            .state
            .stack
            .last()
            .unwrap()
            .source_move
            .as_ref()
            .unwrap()
            .after;
        if expected == Zone::Exile {
            game.move_object(source, Zone::Exile);
        }
        assert_eq!(game.object_view(source).zone, expected);
        assert_ne!(game.object_ref(source), old_receipt);
        settle(&mut game);
        reject(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.object_view(source).zone, expected);
        assert_eq!(game.state.players[player.index()].library, original);
    }
}

#[test]
fn bounce_does_not_trigger_tuck_and_a_token_has_no_surviving_card_to_tuck() {
    let tokens = Card::GoblinArmyToken;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE), (tokens, &SOURCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let original = game.state.players[player.index()].library.clone();
    let card = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    move_with_spell(&mut game, player, card, "Unsummon");
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(card).zone, Zone::Hand);

    let token = spawn(&mut game, player, tokens, Zone::Battlefield);
    move_with_spell(&mut game, player, token, "Murder");
    assert!(game.state.stack.last().unwrap().source_move.is_some());
    settle(&mut game);
    reject(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[player.index()].library, original);
    assert_ne!(game.object_view(token).zone, Zone::Library);
}
