// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5324),
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(2),
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::in_your_graveyard(0),
                    name: "Goblin Gathering",
                }),
            ]),
            tapped: false,
        }],
    ),

    ..CardRules::EMPTY
};
