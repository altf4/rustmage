pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[Instruction::RevealTopLandOrCastFor(generic(1))],
    )],
    ..CardRules::EMPTY
};
