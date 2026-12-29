pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Zombie"],
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            nontoken: true,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    }],
    ..CardRules::EMPTY
};
