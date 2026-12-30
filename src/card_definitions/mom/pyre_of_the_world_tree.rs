pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::Any),
        &[Instruction::damage(2)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DiscardedKinds {
            relation: CastRelation::You,
            kinds: LAND_KIND,
        },
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    ..CardRules::EMPTY
};
