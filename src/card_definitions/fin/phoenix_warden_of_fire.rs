const RISING_FLAMES: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 1 },
    targets: TargetPlan::NONE,
    program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        RISING_FLAMES,
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            ..RISING_FLAMES
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Grouped {
                    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                    constraint: TargetGroupConstraint::TotalManaValueAtMost(6),
                },
            ),
            program: &[
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
