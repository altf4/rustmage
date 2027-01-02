pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5412),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Forest"),
                ..CountFilter::controlled(LAND_KIND)
            })),
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
