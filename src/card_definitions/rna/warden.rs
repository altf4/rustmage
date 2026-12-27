pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card(11425),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11235)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
