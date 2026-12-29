pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Zombie"],
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            nontoken: true,
            ..DepartureRule::DIES
        }),
        &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    )],
    ..CardRules::EMPTY
};
