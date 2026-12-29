pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(5)]),
    extras: &CardExtras {
        adventure_parent: Some(Card(3936)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
