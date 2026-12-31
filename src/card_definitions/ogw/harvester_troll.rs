pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_sacrifice(
            SacrificeFilter {
                kinds: CREATURE_KIND | LAND_KIND,
                ..SacrificeFilter::ANY
            },
            1,
        ),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
    ])],
    ..CardRules::EMPTY
};
