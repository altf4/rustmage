pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5302), 1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16562)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
