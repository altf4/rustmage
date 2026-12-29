// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 1,
                minimum: 2,
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    other: true,
                    nonland: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 2,
                minimum: 2,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEvokedEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSourceByController],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    extras: &CardExtras {
        evoke_costs: &[
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 1, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        cost_alternatives: &[
            ManaCost {
                colored: [0, 1, 1, 0, 0, 0],
                generic: 4,
            },
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 4,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 1, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
