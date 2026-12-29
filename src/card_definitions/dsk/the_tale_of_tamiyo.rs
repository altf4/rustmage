// Directly authored from the paired Oracle and pinned XMage sources.
const MILL_CHAPTER: &[Instruction] = &[
    Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
    Instruction::DrawAndRepeatMillingIfSharedType,
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: MILL_CHAPTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: MILL_CHAPTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: MILL_CHAPTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Union(&[
                    TargetRule::in_your_graveyard(4 | 8),
                    TargetRule::Filtered {
                        base: &TargetRule::in_your_graveyard(PLANESWALKER_KIND),
                        predicate: &TargetPredicate::Subtype("Tamiyo"),
                    },
                ]),
            ),
            program: &[Instruction::ExileTargetsCopyCastPaid],
        },
    ],
    ..CardRules::EMPTY
};
