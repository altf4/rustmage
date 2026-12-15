pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost {
                generic: 5,
                colored: [0, 1, 0, 0, 0, 0],
            }],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: usize::MAX,
        }),
        program: &[
            Instruction::UpToTargets(AmountValue::SourceMutations),
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
