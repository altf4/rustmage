pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::Impostor,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDiesWithCounter {
                relation: CastRelation::You,
                kind: CounterKind::Impostor,
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::OtherThanEventObject {
                    base: &TargetRule::in_your_graveyard(1),
                    excluded: None,
                },
            ),
            program: &[
                Instruction::ExileEventGraveyardCard,
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
    ],
    ..CardRules::EMPTY
};
