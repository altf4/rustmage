pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5258),
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                INSTANT_OR_SORCERY,
            ))),
            tapped: true,
        }],
    ),
    ..CardRules::EMPTY
};
