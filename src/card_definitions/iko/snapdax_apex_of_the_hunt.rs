pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::MUTATE.union(Keywords::DOUBLE_STRIKE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 2,
                    colored: [2, 0, 1, 0, 0, 0],
                },
                ManaCost {
                    generic: 2,
                    colored: [2, 0, 0, 1, 0, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::damage(4), Instruction::gain_life(4)],
    }],
    ..CardRules::EMPTY
};
