pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PhaseOutChosenControlled {
                kinds: 1 | 64,
                maximum: AmountValue::KickerCount,
            },
            Instruction::DamagePlayerPermanents {
                players: PlayerSet::Each,
                kinds: 1 | 64,
                amount: AmountValue::Fixed(5),
            },
        ],
    ),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 1,
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
