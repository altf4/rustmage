pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
        &[Instruction::ReturnToHand, Instruction::ManifestDread],
    ),
    ..CardRules::EMPTY
};
