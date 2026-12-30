pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5302), 1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1837)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
