pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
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
                    colored: [0, 0, 0, 1, 0, 0],
                    generic: 2,
                },
                skip: 1,
            },
            Instruction::ReturnSourceTappedAttacking,
        ],
    }],
    ..CardRules::EMPTY
};
