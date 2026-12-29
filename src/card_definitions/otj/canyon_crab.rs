pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[Instruction::grow(Subject::Source, 2, -2)],
    )],
    ..CardRules::EMPTY
};
