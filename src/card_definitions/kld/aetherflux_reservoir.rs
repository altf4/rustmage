pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::SpellsCastThisTurn),
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            life: 50,
            ..ActivationCost::ZERO
        },
        one(TargetRule::Any),
        &[Instruction::damage(50)],
    )],
    ..CardRules::EMPTY
};
