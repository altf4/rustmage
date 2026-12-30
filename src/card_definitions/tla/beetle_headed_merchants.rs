pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_sacrifice(
            SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            },
            2,
        ),
        Instruction::draw(1),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
    ])],
    ..CardRules::EMPTY
};
