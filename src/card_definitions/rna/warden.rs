pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(11425), 1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11235)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
