pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 2,
                    colored: [2, 0, 0, 0, 0, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [1, 0, 1, 0, 0, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [0, 0, 2, 0, 0, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        }),
        program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
