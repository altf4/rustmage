pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::OPPOSING_CREATURES_OR_PLANESWALKERS,
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    ..CardRules::EMPTY
};
