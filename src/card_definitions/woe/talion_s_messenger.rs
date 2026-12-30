pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::attack_with(1, AttackerFilter::Subtype("Faerie")),
            &[
                Instruction::draw(1),
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                    remember: Some(DiscardResult::Count),
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Faerie"),
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
