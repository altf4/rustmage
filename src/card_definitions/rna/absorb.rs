pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::Counter, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
