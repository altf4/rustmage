pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[
            Instruction::DESTROY,
            Instruction::GainLife(PlayerSet::TargetController, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
