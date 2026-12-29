const KEYWORDS: Keywords = Keywords::REACH.union(Keywords::VIGILANCE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_group_counters(
                BattlefieldGroup::Creatures(&[
                    CreatureFilter {
                        tokens: Some(true),
                        ..CreatureFilter::OTHER_YOURS
                    },
                    CreatureFilter {
                        subtype: Some("Rabbit"),
                        ..CreatureFilter::OTHER_YOURS
                    },
                ]),
                CounterKind::PlusOne,
                1,
            ),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 10),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
