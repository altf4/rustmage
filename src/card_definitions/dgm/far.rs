pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19997)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
