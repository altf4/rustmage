const CHOOSE_CREATURE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberPermanents {
        require_battlefield_source: false,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::CREATURE,
    amount: AmountValue::Fixed(1),
    optional_skip: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                CHOOSE_CREATURE,
                Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                CHOOSE_CREATURE,
                Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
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
