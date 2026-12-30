pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::EXILE, Instruction::lose_life(3)],
    ),
    ..CardRules::EMPTY
};
