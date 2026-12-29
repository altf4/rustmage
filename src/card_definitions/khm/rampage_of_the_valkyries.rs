pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5569), 1)]),
        TriggeredAbility::on_departure(
            DepartureRule {
                subtypes: &["Angel"],
                ..DepartureRule::YOUR_PERMANENT_DIES
            },
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
