//! Synthetic programs shared by the set scenarios and the public-play fork audit.
use rustmage_core::cards::{
    authored::{CardExtras, CardRules, one},
    *,
};

pub const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::CounterExileCast]),
    ..CardRules::EMPTY
};

pub const NONCREATURES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(4),
            result: LibraryExile::CastNoncreatureFreeThisTurn,
        }],
    ),
    ..CardRules::EMPTY
};

pub const EXILE_X: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ExileTargetTopCastFreeUpTo(
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
