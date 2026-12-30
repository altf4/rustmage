pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: false,
        },
        &[Instruction::ExileSourceFromZone(TargetZone::Battlefield)],
    )],
    extras: &CardExtras {
        self_exile_cast: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
