pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::crew::<2>()],
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_sacrifice(
            SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            },
            2,
        ),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::MENACE,
        },
    ])],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
