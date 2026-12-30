pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5245),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                cards_only: true,
                ..CountFilter::controlled(CREATURE_KIND)
            })),
            tapped: false,
        }]),
        TriggeredAbility::attacks(&[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            1,
        )]),
    ],
    ..CardRules::EMPTY
};
