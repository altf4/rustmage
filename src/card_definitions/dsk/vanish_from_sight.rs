pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::OwnerLibrary, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
