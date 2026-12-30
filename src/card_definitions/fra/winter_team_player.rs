pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            0,
        )],
    )],
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
