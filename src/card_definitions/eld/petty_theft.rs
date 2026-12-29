pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10396)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
