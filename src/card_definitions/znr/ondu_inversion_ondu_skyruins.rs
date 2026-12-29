pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter::NONLAND]),
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    ..CardRules::EMPTY
};
