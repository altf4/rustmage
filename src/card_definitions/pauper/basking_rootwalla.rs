pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::ZERO)],
    )],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
            &[Instruction::grow(Subject::Source, 2, 2)],
        )
    }],
    ..CardRules::EMPTY
};
