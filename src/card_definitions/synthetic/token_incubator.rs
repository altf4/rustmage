pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
