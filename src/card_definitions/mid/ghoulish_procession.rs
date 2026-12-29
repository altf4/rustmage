pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDepartureBatch(
            DepartureRule {
                nontoken: true,
                ..DepartureRule::CREATURE_DIES
            },
        )),
        &[Instruction::create_tokens(Card::from_catalogue_id(8111), 1)],
    )],
    ..CardRules::EMPTY
};
