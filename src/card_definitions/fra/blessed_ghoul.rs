pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::White])],
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
