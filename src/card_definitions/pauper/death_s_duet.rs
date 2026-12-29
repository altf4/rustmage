pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::in_your_graveyard(1),
            min: 2,
            max: 2,
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
