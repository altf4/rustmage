pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::OwnerLibrary, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
