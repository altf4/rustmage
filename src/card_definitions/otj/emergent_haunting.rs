pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceNoncreature,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
        },
        &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Spirit"]),
                base: Some((3, 3)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::Permanent,
            },
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        &[Instruction::surveil(1)],
    )],
    ..CardRules::EMPTY
};
