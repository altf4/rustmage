const VAMPIRE_DEMON: Card = Card::from_catalogue_id(5578);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::DescendedThisTurn, 1),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2]))
        },
        &[Instruction::create_tokens(VAMPIRE_DEMON, 1)],
    )],
    ..CardRules::EMPTY
};
