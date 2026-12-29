pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            &[Instruction::draw(1)],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
