pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost {
                generic: 5,
                colored: [0, 0, 0, 0, 1, 0],
            }],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileUntilPermanents {
                amount: AmountValue::SourceMutations,
                nonland: false,
            },
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    }],
    ..CardRules::EMPTY
};
