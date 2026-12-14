use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::{
    ability_world::CharacteristicWorld,
    funding::{FundingGoal, FundingState},
};
use rustmage_core::{cards::*, engine::*};

const ACTUAL_DAMAGE: StatValue = StatValue::OpponentNoncombatDamageReceivedThisTurn;

const DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: ACTUAL_DAMAGE,
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        }],
        ..CardExtras::EMPTY
    },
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
