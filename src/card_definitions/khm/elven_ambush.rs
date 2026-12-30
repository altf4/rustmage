pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5310),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Elf"),
                ..CountFilter::controlled(0)
            })),
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
