pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::Destroy,
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};
