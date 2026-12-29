pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(6)],
    }],

    ..CardRules::EMPTY
};
