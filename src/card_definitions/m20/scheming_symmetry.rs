pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::PLAYER,
            min: 2,
            max: 2,
        }),
        &[Instruction::EachTargetedPlayerSearchesToTop],
    ),
    ..CardRules::EMPTY
};
