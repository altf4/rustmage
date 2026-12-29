pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
        &[Instruction::RETURN_TO_HAND, Instruction::ManifestDread],
    ),
    ..CardRules::EMPTY
};
