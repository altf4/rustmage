pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            ..DepartureRule::DIES
        }),
        &[Instruction::may(1), Instruction::gain_life(5)],
    )],
    ..CardRules::EMPTY
};
