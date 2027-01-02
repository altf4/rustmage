pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ENCHANTMENT), &[Instruction::DESTROY]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20081)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
