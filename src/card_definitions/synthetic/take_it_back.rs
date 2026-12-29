pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::ReturnSpellToHand]),
    extras: &CardExtras {
        adventure_parent: Some(Card(4011)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
