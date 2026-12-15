pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 2, 0, 0, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 1, 0, 1, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 2, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Kinds(1 | 2 | 16 | 32 | 64 | 256),
        }),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
