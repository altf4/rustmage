pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_most(StatValue::ControllerHandSize, 0),
                event: &TriggerCondition::SelfEntersOrAttacks,
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(2)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Red],
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
