pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SacrificeNonlandsExceptTypeChoices {
            by_controller: false,
        }],
    ),
    ..CardRules::EMPTY
};
