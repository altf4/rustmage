pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Lore,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)),
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 1,
            amount: AmountValue::SourceCounterQuantity(CounterKind::Lore),
        }],
    )],
    ..CardRules::EMPTY
};
