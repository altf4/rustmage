pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Destroy, Instruction::Surveil(2)],
    ),
    ..CardRules::EMPTY
};
