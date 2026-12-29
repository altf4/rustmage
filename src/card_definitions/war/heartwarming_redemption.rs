pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::Count),
            },
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
            ),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControllerHandSize),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
