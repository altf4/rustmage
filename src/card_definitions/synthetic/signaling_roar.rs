pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5270), 1)],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(3525)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
