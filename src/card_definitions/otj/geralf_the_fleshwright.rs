const ZOMBIE_ROGUE: Card = Card::from_catalogue_id(5305);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::When {
                    guard: StepGuard::at_least(StatValue::SpellsCastThisTurn, 2),
                    event: &TriggerCondition::SpellCast {
                        relation: CastRelation::You,
                        filter: CastFilter::Any,
                        ordinal: None,
                    },
                },
            },
            &[Instruction::create_tokens(ZOMBIE_ROGUE, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Zombie"])),
            &[Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: AmountValue::OtherZombieEntriesThisTurn,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
