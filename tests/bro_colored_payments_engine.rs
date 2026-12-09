//! Count actual colored units paid, separately from chosen X, mana symbols, and colorless mana.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
use std::num::NonZeroU16;

const GOLEM: Card = Card::from_catalogue_id(2731);
const PAIRS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::Divided {
                value: &AmountValue::ManaSpentOfColor(ChoiceColor::White),
                divisor: NonZeroU16::new(2).unwrap(),
            },
        )],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::PerColorPair {
                color: ChoiceColor::Green,
                counters: 3,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FEW_COLORS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::IfFewerColors {
                minimum: 2,
                counters: 2,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn colored_pairs_are_fixed_on_entry_and_survive_in_the_queued_trigger() {
    let _rules = fixture_rules::activate(&[(GOLEM, &PAIRS)]);
    let player = Player::P0;
    for (payment, counters, drawn) in [
        ([3, 0, 0, 0, 4, 0], 6, 1),
        ([4, 0, 0, 0, 3, 0], 3, 2),
        ([0, 0, 0, 0, 1, 6], 0, 0),
    ] {
        let mut game = scenario(player);
        let golem = spawn(&mut game, player, GOLEM, Zone::Hand);
        act(
            &mut game,
            Action::Cast {
                card: golem,
                target: None,
                payment,
            },
        );
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(golem).zone, Zone::Battlefield);
        assert_eq!(game.object_view(golem).counters.plus_one, counters);
        game.move_object(golem, Zone::Exile);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            drawn
        );
    }
}

#[test]
fn entry_color_threshold_treats_colorless_and_noncast_entries_as_zero_colors() {
    let _rules = fixture_rules::activate(&[(GOLEM, &FEW_COLORS)]);
    let player = Player::P1;
    for (payment, counters) in [
        (Some([0, 0, 0, 0, 0, 7]), 2),
        (Some([0, 0, 0, 0, 5, 2]), 2),
        (Some([1, 0, 0, 0, 5, 1]), 0),
        (None, 2),
    ] {
        let mut game = scenario(player);
        let golem = spawn(&mut game, player, GOLEM, Zone::Hand);
        if let Some(payment) = payment {
            act(
                &mut game,
                Action::Cast {
                    card: golem,
                    target: None,
                    payment,
                },
            );
            settle(&mut game);
        } else {
            game.move_object(golem, Zone::Battlefield);
        }
        assert_eq!(game.object_view(golem).counters.plus_one, counters);
    }
}
