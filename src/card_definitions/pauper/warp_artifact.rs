pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::damage_players(PlayerSet::Active, 1)],
    )],

    ..CardRules::EMPTY
};
