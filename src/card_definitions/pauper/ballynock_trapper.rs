pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::WHITE,
            },
            ordinal: None,
        },
        &[Instruction::may(1), Instruction::Untap(Subject::Source)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
