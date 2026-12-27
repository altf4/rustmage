pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::ReturnToHand]),
    extras: &CardExtras {
        adventure_parent: Some(Card(16552)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
