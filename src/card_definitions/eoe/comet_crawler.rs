pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_sacrifice(
            SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            },
            1,
        ),
        Instruction::grow(Subject::Source, 2, 0),
    ])],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
