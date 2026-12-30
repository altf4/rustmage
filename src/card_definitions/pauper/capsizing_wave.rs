pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        adventure_parent: Some(Card(16552)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
