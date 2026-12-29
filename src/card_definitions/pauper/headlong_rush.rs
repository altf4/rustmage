pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grant_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            Keywords::FIRST_STRIKE,
        )],
    ),
    ..CardRules::EMPTY
};
