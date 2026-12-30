pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discover(AmountValue::Fixed(10)),
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5302),
                amount: AmountValue::DiscoverManaValueShortfall,
                tapped: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
