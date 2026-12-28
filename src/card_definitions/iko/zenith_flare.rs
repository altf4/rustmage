pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::RememberCount(AmountValue::ControllerCyclingCardsInGraveyard),
            Instruction::Damage(AmountValue::RememberedCount),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};
