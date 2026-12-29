pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            relation: CastRelation::You,
            ..DepartureRule::DIES
        }),
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
