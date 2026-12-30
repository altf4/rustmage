pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[Instruction::gain_life(1)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
