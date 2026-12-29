pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                base: Some((1, 1)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    )],
    ..CardRules::EMPTY
};
