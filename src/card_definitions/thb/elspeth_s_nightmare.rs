const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: OPPONENT,
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: CREATURE_KIND | LAND_KIND,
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
