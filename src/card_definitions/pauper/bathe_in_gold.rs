pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card(5302),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16562)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
