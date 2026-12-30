pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        bargain_reduction: Some(2),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
