pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5284),
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::battlefield(
                        CastRelation::Opponent,
                        ARTIFACT_KIND,
                    )),
                    minimum: 1,
                }),
            ]),
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2339)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
