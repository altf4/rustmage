pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5272),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Plains"),
                    ..CountFilter::controlled(0)
                })),
                tapped: false,
            },
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
