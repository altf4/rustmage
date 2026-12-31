pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colorless,
            ordinal: None,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::TAP,
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
