pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::Counter, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
