pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter::YOURS.with_subtype("Hero"),
                qualification: DamageQualification::Any,
            },
            combat_only: false,
            opponent_only: false,
            one_or_more: true,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            2,
        )],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
