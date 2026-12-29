pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(0)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10383)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
