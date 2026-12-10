pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING
        .union(Keywords::HASTE)
        .union(Keywords::CANT_BLOCK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::CreaturesAttackDeclared {
                minimum: 3,
                power_min: None,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: [0, 0, 0, 2, 0, 0],
                    generic: 0,
                },
                skip: 1,
            },
            Instruction::ReturnSourceTappedAttackingWithCounter(CounterKind::PlusOne),
        ],
    }],
    ..CardRules::EMPTY
};
