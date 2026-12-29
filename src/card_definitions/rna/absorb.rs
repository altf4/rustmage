pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::Counter, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
