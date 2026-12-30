pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Zombie"],
            subject: DepartureSubject::SelfOrOtherMatching,
            nontoken: true,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    )],
    ..CardRules::EMPTY
};
