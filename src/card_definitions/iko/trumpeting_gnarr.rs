pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 3,
                    colored: [0, 0, 0, 0, 2, 0],
                },
                ManaCost {
                    generic: 3,
                    colored: [0, 1, 0, 0, 1, 0],
                },
                ManaCost {
                    generic: 3,
                    colored: [0, 2, 0, 0, 0, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5271),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
