pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5237), 4)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19970)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
