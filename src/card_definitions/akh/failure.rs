pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Spell), &[Instruction::ReturnSpellToHand]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17567)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
