pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::ScheduleStepThisTurn {
            step: TriggerStep::MainPhases,
            relation: CastRelation::You,
            ability: 1,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2])),
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
