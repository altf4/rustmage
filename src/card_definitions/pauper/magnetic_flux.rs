pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grant_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            }]),
            Keywords::FLYING,
        )],
    ),
    ..CardRules::EMPTY
};
