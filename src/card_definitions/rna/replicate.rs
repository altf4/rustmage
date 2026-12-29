pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::copy_tokens(Subject::Targets, 1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11373)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
