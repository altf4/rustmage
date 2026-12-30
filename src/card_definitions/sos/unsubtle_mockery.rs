pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage(4), Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
