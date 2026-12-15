pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MUTATE
        .union(Keywords::FLYING)
        .union(Keywords::FIRST_STRIKE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 1,
                    colored: [1, 0, 0, 2, 0, 0],
                },
                ManaCost {
                    generic: 1,
                    colored: [0, 1, 0, 2, 0, 0],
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
                max_mana: 3,
            },
            predicate: &TargetPredicate::WithoutKinds(1),
        }),
        program: &[Instruction::CastTargetedGraveyardFreeWithoutExile],
    }],
    ..CardRules::EMPTY
};
