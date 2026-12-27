pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Damage(2)]),
    extras: &CardExtras {
        split_parent: Some(Card(16530)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
