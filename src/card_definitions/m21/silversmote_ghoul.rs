pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 3),
            },
        },
        &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
