pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::Counter, Instruction::UntapLands(4)],
    ),
    ..CardRules::EMPTY
};
