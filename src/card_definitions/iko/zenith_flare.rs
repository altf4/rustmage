pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::RememberCount(AmountValue::ControllerCyclingCardsInGraveyard),
            Instruction::DamageScaled(AmountValue::RememberedCount),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};
