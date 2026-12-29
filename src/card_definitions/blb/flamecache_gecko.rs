pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentLostLife,
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 1, 1, 0, 0,
        ]))],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
