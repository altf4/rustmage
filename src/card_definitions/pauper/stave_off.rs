pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::PROTECTION_FROM_COLOR],
    ),
    ..CardRules::EMPTY
};
