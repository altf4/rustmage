pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ARTIFACT), &[Instruction::DESTROY]),
    extras: &CardExtras {
        adventure_parent: Some(Card(10483)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
