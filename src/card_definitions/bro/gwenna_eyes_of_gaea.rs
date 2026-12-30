pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreaturePowerAtLeast(5),
            ordinal: None,
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::Untap(Subject::Source),
        ],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: colors::ALL,
                amount: 2,
            },
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellsOrActivations),
        },
    )])],
    ..CardRules::EMPTY
};
