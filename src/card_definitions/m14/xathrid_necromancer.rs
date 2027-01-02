pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Human"],
            ..DepartureRule::SELF_OR_YOUR_CREATURE_DIES
        },
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(5258),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
