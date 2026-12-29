pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::NONLAND_PERMANENTS,
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    ..CardRules::EMPTY
};
