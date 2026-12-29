pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[Instruction::Adapt(1)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCountersAdded {
            kind: CounterKind::PlusOne,
            controller_only: false,
        },
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    ..CardRules::EMPTY
};
