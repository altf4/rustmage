pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(16 | 32, TargetRelation::Any)),
        &[Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        has_conspire: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
