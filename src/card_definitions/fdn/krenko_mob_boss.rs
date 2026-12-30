pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(5324),
        amount: AmountValue::Stat(StatValue::Count(CountFilter {
            subtype: Some("Goblin"),
            ..CountFilter::controlled(0)
        })),
        tapped: false,
    }])],
    ..CardRules::EMPTY
};
