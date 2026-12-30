pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5246), 1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2057)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
