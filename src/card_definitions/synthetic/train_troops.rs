pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5259), 2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2143)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
