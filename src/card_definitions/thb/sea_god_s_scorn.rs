pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: object(1 | 32),
            min: 0,
            max: 3,
        }),
        &[Instruction::ReturnAllTargetsToHand],
    ),
    ..CardRules::EMPTY
};
