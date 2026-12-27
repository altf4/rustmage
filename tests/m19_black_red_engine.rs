//! Shared Core Set 2019 black and red rules.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

#[test]
fn gold_corpse_and_phylactery_use_distinct_named_counter_storage_and_actions() {
    let kinds = [
        CounterKind::Gold,
        CounterKind::Corpse,
        CounterKind::Phylactery,
    ];
    let mut counters = Counters::of(CounterKind::Hit, 1);
    for (index, kind) in kinds.into_iter().enumerate() {
        counters.add(kind, index as u64 + 2);
        let action = Action::ChooseTargetCounterKindToPut { counter: kind };
        let wire = serde_json::to_value(&action).unwrap();
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), action);
        assert!(kind.is_named());
    }
    let wire = serde_json::to_value(&counters).unwrap();
    assert_eq!(
        wire["named"],
        serde_json::json!([["Hit", 1], ["Gold", 2], ["Corpse", 3], ["Phylactery", 4]])
    );
    assert_eq!(serde_json::from_value::<Counters>(wire).unwrap(), counters);
}

const CHOSEN_X_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::DamageChosenX {
            unpreventable_at: 5,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        uncounterable_x_minimum: Some(5),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn cast_with_x(game: &mut Game, spell: CardId, value: u32, target: Target) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseX { value });
    act(game, Action::ChooseTarget { target });
    pay(game);
}

#[test]
fn chosen_x_threshold_is_local_to_the_exact_spell_and_damage_event() {
    let definition = Card::from_name("Electrodominance").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_X_DAMAGE)]);
    for player in [Player::P0, Player::P1] {
        for value in [4, 5] {
            let mut game = scenario(player);
            let opponent = player.other();
            let victim = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
            game.add_counter(victim, CounterKind::Shield, 1);
            let spell = spawn(&mut game, player, definition, Zone::Hand);
            let response = put(&mut game, opponent, "Counterspell", Zone::Hand);
            cast_with_x(&mut game, spell, value, Target::Card(victim));

            let mut countered = game.clone();
            act(&mut countered, Action::Pass);
            cast(&mut countered, response, Some(Target::Spell(spell)));
            settle(&mut countered);
            assert_eq!(
                countered.counter_count(victim, CounterKind::Shield),
                u64::from(value == 4)
            );
            assert_eq!(
                countered.object_view(victim).damage,
                if value == 4 { 0 } else { 5 }
            );

            settle(&mut game);
            assert_eq!(game.counter_count(victim, CounterKind::Shield), 0);
            assert_eq!(
                game.object_view(victim).damage,
                if value == 4 { 0 } else { 5 }
            );

            let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
            game.add_counter(second, CounterKind::Shield, 1);
            let shock = put(&mut game, player, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Card(second)));
            settle(&mut game);
            assert_eq!(game.object_view(second).zone, Zone::Battlefield);
            assert_eq!(game.object_view(second).damage, 0);
        }
    }
}

#[test]
fn copied_chosen_x_spell_keeps_both_thresholds_after_the_original_returns_to_hand() {
    let player = Player::P0;
    let opponent = player.other();
    let definition = Card::from_name("Electrodominance").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_X_DAMAGE)]);
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, definition, Zone::Hand);
    let copier = put(&mut game, player, "Narset's Reversal", Zone::Hand);
    let response = put(&mut game, opponent, "Counterspell", Zone::Hand);
    let victim = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    game.add_counter(victim, CounterKind::Shield, 1);
    cast_with_x(&mut game, spell, 5, Target::Card(victim));
    cast(&mut game, copier, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    let copy = game.state.stack.iter().find(|item| item.is_copy).unwrap();
    assert_eq!(copy.x, Some(5));
    let copy = Target::Stack(copy.id);
    assert_eq!(game.actor(), Some(player));
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(copy));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 5);
}

const TARGET_PLAYER_AND_BOARD_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::DamageTargetPlayerAndTheirCreatures {
            group: 0,
            player_amount: 3,
            creature_amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn one_player_target_takes_damage_together_with_only_their_live_creatures() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &TARGET_PLAYER_AND_BOARD_DAMAGE)]);
    let caster = Player::P0;
    for recipient in [caster, caster.other()] {
        let mut game = scenario(caster);
        let creature = put(&mut game, recipient, "Bear Cub", Zone::Battlefield);
        let opposing = put(&mut game, recipient.other(), "Bear Cub", Zone::Battlefield);
        let late = put(
            &mut game,
            recipient.other(),
            "Hill Giant",
            Zone::Battlefield,
        );
        let spell = put(&mut game, caster, "Shock", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(recipient),
            },
        );
        pay(&mut game);
        let late_ref = game.object_ref(late);
        game.change_controller(late_ref, recipient);
        settle(&mut game);
        assert_eq!(game.state.players[recipient.index()].life, 17);
        assert_eq!(game.state.players[recipient.other().index()].life, 20);
        assert_eq!(game.object_view(creature).damage, 1);
        assert_eq!(game.object_view(late).damage, 1);
        assert_eq!(game.object_view(opposing).damage, 0);
    }
}

#[test]
fn rounded_up_life_losses_commit_for_both_players_before_loss_observers() {
    const HALF: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseHalfLifeRoundedUp(PlayerSet::Each)],
        ),
        ..CardRules::EMPTY
    };
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::When {
                event: &TriggerCondition::LifeLost {
                    relation: CastRelation::Opponent,
                },
                guard: StepGuard::Threshold {
                    value: StepValue::Life,
                    minimum: None,
                    maximum: Some(9),
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let observe = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &HALF), (observe, &OBSERVER)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        game.state.players[caster.index()].life = 13;
        game.state.players[caster.other().index()].life = 19;
        spawn(&mut game, caster.other(), observe, Zone::Battlefield);
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.state.players[caster.index()].life, 6);
        assert_eq!(game.state.players[caster.other().index()].life, 9);
        assert_eq!(
            game.state.players[caster.other().index()].cards_drawn_this_turn,
            1
        );
    }
}
