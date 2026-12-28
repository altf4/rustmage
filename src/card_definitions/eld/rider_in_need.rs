pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5259), 1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10374)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
