pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::grow_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            -2,
            -2,
        )]),
        TriggeredAbility::on_departure(
            DepartureRule::OPPOSING_CREATURE_DIES,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
