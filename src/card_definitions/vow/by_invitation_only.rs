pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseNumberEachPlayerSacrificesCreatures {
            minimum: 0,
            maximum: 13,
        }],
    ),
    ..CardRules::EMPTY
};
