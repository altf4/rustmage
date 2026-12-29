pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]))
            },
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::cannot_be_blocked(Subject::Targets),
                Instruction::ScheduleEndCombatWithTargets {
                    ability: 0,
                    include_source: true,
                },
            ],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 4]))
            },
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::cannot_be_blocked(Subject::Targets),
                Instruction::ScheduleEndCombatWithTargets {
                    ability: 0,
                    include_source: false,
                },
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::DestroyDelayedBattlefieldObjects],
    )],
    ..CardRules::EMPTY
};
