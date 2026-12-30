pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    extras: &CardExtras {
        bargain_reduction: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
