pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5323), 2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(3387)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
