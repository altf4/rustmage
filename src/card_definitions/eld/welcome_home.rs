pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5414),
            amount: 3,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10518)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
