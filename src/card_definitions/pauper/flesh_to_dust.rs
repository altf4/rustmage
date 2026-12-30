pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DESTROY_WITHOUT_REGENERATION],
    ),
    ..CardRules::EMPTY
};
