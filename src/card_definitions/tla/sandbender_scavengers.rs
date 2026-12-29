pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::dies(&[
            Instruction::MayExileDepartedSource { skip: 1 },
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Reflexive(2),
            },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::GraveCreatureSourcePower { maximum: None }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
