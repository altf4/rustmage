// Direct typed behavior from complete frozen Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::CounterPlacedByYou {
                kind: CounterKind::PlusOne,
                filter: CountFilter::battlefield(CastRelation::Any, CREATURE_KIND),
            }),
            &[Instruction::create_tokens(Card(5249), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
