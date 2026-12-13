const HALF_ROUNDED_UP: AmountValue = AmountValue::Divided {
    value: &AmountValue::Sum(&[AmountValue::RememberedExileManaValue, AmountValue::Fixed(1)]),
    divisor: std::num::NonZeroU16::new(2).unwrap(),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                        kinds: 4 | 8,
                        to_bottom: false,
                    },
                    players: PlayerSet::Controller,
                    amount: 1,
                    optional_skip: None,
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                },
                Instruction::PutCountersScaled {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: HALF_ROUNDED_UP,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
