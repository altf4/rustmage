pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MUTATE
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 4,
                    colored: [0, 0, 2, 0, 1, 0],
                },
                ManaCost {
                    generic: 4,
                    colored: [1, 0, 2, 0, 0, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::up_to(
            usize::MAX,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                constraint: TargetGroupConstraint::TotalPowerAtMost(10),
            },
        ),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
