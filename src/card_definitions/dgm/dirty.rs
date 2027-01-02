pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19991)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
