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
        targets: TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        program: &[
            Instruction::UpToTargets(AmountValue::SourceMutations),
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
