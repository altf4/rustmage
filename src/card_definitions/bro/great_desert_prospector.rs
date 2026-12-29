pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(6972),
        amount: AmountValue::Stat(StatValue::Count(CountFilter {
            other: true,
            ..CountFilter::controlled(CREATURE_KIND)
        })),
        tapped: true,
    }])],
    ..CardRules::EMPTY
};
