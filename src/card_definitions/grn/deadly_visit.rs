pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Destroy, Instruction::surveil(2)],
    ),
    ..CardRules::EMPTY
};
