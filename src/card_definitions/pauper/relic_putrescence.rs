pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedPermanentBecomesTapped,
        &[Instruction::AddPoison(PlayerSet::EventObjectController, 1)],
    )],

    ..CardRules::EMPTY
};
