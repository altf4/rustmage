use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::{
    ability_world::CharacteristicWorld,
    funding::{FundingGoal, FundingState},
};
use rustmage_core::{cards::*, engine::*};

const ACTUAL_DAMAGE: StatValue = StatValue::OpponentNoncombatDamageReceivedThisTurn;

const DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: ACTUAL_DAMAGE,
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};

const PROTECTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PlayerProtectionUntilNextTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn discount_counts_opponents_actual_noncombat_damage_from_any_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DISCOUNT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    let dealer = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let source = game.damage_source(dealer);
    game.apply_damage_batch(&[
        DamageEvent {
            source,
            target: Target::Player(opponent),
            amount: 2,
            combat: false,
            preventable: true,
        },
        DamageEvent {
            source,
            target: Target::Player(opponent),
            amount: 4,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source,
            target: Target::Player(player),
            amount: 3,
            combat: false,
            preventable: true,
        },
    ]);
    game.gain_life(opponent, 5);
    assert_eq!(
        game.damage_turn_facts(opponent).received_noncombat_amount,
        2
    );
    assert_eq!(game.damage_turn_facts(opponent).received_total, 6);

    let announce = Action::AnnounceCast { card: spell };
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut game, announce.clone());
    game.state.players[player.index()].mana[5] = 1;
    act(&mut game, announce);
    let cost = game.mana_payment_domain().unwrap();
    assert_eq!(cost.required, [0, 0, 0, 1, 0, 0]);
    assert_eq!(cost.generic, 1);
    pay(&mut game);
}

#[test]
fn projected_mana_damage_uses_actual_receipts_and_does_not_mutate_the_game() {
    let shield = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(shield, &PROTECTION)]);
    let payer = Player::P1;
    let opponent = payer.other();
    let mut initial = scenario(payer);
    let source_id = spawn(&mut initial, payer, Card::GrizzlyBears, Zone::Battlefield);
    let protector = spawn(&mut initial, payer, shield, Zone::Hand);
    let observed = spawn(&mut initial, opponent, Card::HillGiant, Zone::Hand);
    let source = initial.object_ref(source_id);
    for protected in [false, true] {
        let mut game = initial.clone();
        if protected {
            cast(&mut game, protector, None);
            settle(&mut game);
        }
        let snapshot = game.snapshot();
        let goal = FundingGoal {
            actor: payer,
            required: [0; 6],
            generic: 0,
            source: None,
            reserve: None,
        };
        let world = FundingState::from_game(&game, &goal);
        assert!(world.visit_mana_damage(source, None, 2, &mut |first| {
            first
                .clone()
                .visit_mana_damage(source, None, 3, &mut |second| {
                    let expected = if protected { 0 } else { 5 };
                    assert_eq!(
                        second.damage_turn(payer).received_noncombat_amount,
                        expected
                    );
                    assert_eq!(second.damage_turn(opponent).received_noncombat_amount, 0);
                    let projected = second.projected_event_game();
                    assert_eq!(
                        projected.damage_turn_facts(payer).received_noncombat_amount,
                        expected
                    );
                    assert_eq!(
                        game.stat_value_in_world(
                            second,
                            ACTUAL_DAMAGE,
                            game.object_ref(observed),
                            opponent
                        ),
                        expected as i128
                    );
                    true
                })
        }));
        assert_eq!(game.snapshot(), snapshot);
    }
}

#[test]
fn noncombat_damage_rolls_over_for_only_the_player_who_received_it() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Graveyard);
    let creature = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let amount = i128::from(u64::MAX) + 3;
    game.state.players[opponent.index()].life = amount + 20;
    game.apply_damage_batch(&[
        DamageEvent {
            source: game.damage_source(spell),
            target: Target::Player(opponent),
            amount,
            combat: false,
            preventable: true,
        },
        DamageEvent {
            source: game.damage_source(creature),
            target: Target::Player(player),
            amount: 2,
            combat: true,
            preventable: true,
        },
    ]);
    assert_eq!(
        game.damage_turn_facts(opponent).received_noncombat_amount,
        amount.unsigned_abs()
    );
    let before = game.observe(player);
    assert!(!before.players[player.index()].noncombat_damage_this_turn);
    assert!(before.players[opponent.index()].noncombat_damage_this_turn);
    let snapshot = game.snapshot();

    for expected in [true, false] {
        let turn = game.state.turn;
        game.begin_step(Step::End);
        game.give_priority();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.turn, turn + 1);
        let after = game.observe(player);
        assert!(!after.players[player.index()].noncombat_damage_last_turn);
        assert_eq!(
            after.players[opponent.index()].noncombat_damage_last_turn,
            expected
        );
        for player in [player, opponent] {
            assert!(!after.players[player.index()].noncombat_damage_this_turn);
            assert_eq!(game.damage_turn_facts(player).received_noncombat_amount, 0);
        }
    }
    game.restore(&snapshot).unwrap();
    assert_eq!(
        game.damage_turn_facts(opponent).received_noncombat_amount,
        amount.unsigned_abs()
    );
}
