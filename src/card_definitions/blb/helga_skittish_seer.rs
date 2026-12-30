pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Creature,
                minimum: 4,
            },
            ordinal: None,
        },
        &[
            Instruction::draw(1),
            Instruction::gain_life(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::TapSourcePowerChoice { mask: colors::ALL },
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellManaValueAtLeastOrX(4)),
        },
    )])],
    ..CardRules::EMPTY
};
