pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            relation: CastRelation::You,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::surveil(1)],
    }],
    ..CardRules::EMPTY
};
