pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5414), 3)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10518)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
