pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter {
                subtype: Some("Vivien"),
                ..CountFilter::controlled(PLANESWALKER_KIND)
            }),
            1,
        ),
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
