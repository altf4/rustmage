//! Played checks for exact receipts from physical card payments.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const DISCARD_FOR_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER)),
        program: &[
            Instruction::may_pay(
                &[ResolutionCost {
                    mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::DISCARD,
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::damage_amount(AmountValue::PaidDiscardManaValue),
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn attack_payment_uses_the_actual_discarded_cards_mana_value_even_after_madness() {
    let attacker = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(attacker, &DISCARD_FOR_DAMAGE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let wolf = spawn(&mut game, player, attacker, Zone::Battlefield);
        let victim = put(
            &mut game,
            player.other(),
            "Colossal Dreadmaw",
            Zone::Battlefield,
        );
        let discarded = put(&mut game, player, "Fiery Temper", Zone::Hand);
        let kept = put(&mut game, player, "Forest", Zone::Hand);
        let payment = [0, 0, 0, 1, 0, 1];
        game.begin_step(Step::BeginCombat);
        game.prepare_triggers();
        pass_pair(&mut game);
        act(&mut game, Action::Attack { card: wolf });
        act(&mut game, Action::FinishAttackers);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        game.state.players[player.index()].mana = payment;
        pass_pair(&mut game);

        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert_eq!(declined.object_view(discarded).zone, Zone::Hand);
        assert_eq!(declined.object_view(victim).damage, 0);

        let object = game.object_ref(discarded);
        act(&mut game, Action::ChooseAdditionalCost { object });
        assert!(
            game.observe(player.other())
                .resolution_payment
                .unwrap()
                .selected_objects
                .is_empty()
        );
        reject(
            &mut game,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        act(&mut game, Action::PayResolutionMana { payment });
        assert_eq!(game.object_view(discarded).zone, Zone::Exile);
        assert_eq!(game.object_view(kept).zone, Zone::Hand);
        assert_eq!(game.object_view(victim).damage, 3);
        assert!(game.state.resolving.is_none());
        assert_eq!(game.state.stack.len(), 1);
    }
}
