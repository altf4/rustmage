const OPPONENT: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::Destroy],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: OPPONENT,
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: 1 | 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: OPPONENT,
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ],
    ..CardRules::EMPTY
};
