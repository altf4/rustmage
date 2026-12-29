pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::OwnerLibrary, Instruction::scry(2)],
    ),

    ..CardRules::EMPTY
};
