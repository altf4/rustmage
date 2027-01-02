pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(2)]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20071)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
