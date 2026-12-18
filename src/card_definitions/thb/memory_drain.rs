pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::Counter, Instruction::Scry(2)],
    ),
    ..CardRules::EMPTY
};
