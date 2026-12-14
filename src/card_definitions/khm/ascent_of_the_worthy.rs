const CHOOSE_CREATURE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberPermanents {
        require_battlefield_source: false,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        source_only: false,
        kinds: 1,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
        keywords: Keywords::NONE,
    },
    amount: 1,
    optional_skip: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                CHOOSE_CREATURE,
                Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                CHOOSE_CREATURE,
                Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::ReturnGraveyardTargetsWithCreatureTypesAndCounter {
                    types: &["Angel", "Warrior"],
                    counter: CounterKind::Flying,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
