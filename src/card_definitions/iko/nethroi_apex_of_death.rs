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
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                constraint: TargetGroupConstraint::TotalPowerAtMost(10),
            },
            min: 0,
            max: usize::MAX,
        }),
        program: &[Instruction::ReturnAllTargetsToBattlefield],
    }],
    ..CardRules::EMPTY
};
