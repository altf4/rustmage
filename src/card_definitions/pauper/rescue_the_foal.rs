pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16548)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
