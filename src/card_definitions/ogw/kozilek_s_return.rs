pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES,
            AmountValue::Fixed(2),
        )],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::ManaValueMinimum {
                    filter: &CastFilter::CreatureSubtype("Eldrazi"),
                    minimum: 7,
                },
                ordinal: None,
            },
        },
        &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Graveyard), 2),
            Instruction::ExileSourceFromZoneOrSkip {
                zone: TargetZone::Graveyard,
                skip: 1,
            },
            Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(5)),
        ],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
