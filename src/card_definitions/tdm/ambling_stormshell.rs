pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 9),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::attacks(&[
            Instruction::put_counters(Subject::Source, CounterKind::Stun, 3),
            Instruction::draw(3),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Subtype("Turtle"),
                ordinal: None,
            },
            &[Instruction::Untap(Subject::Source)],
        ),
    ],
    ..CardRules::EMPTY
};
