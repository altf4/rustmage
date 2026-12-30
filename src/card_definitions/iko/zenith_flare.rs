pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::RememberCount(AmountValue::ControllerCyclingCardsInGraveyard),
            Instruction::damage_amount(AmountValue::MovedCount),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
