pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(3),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::Modal(&[
                SpellMode {
                    text: "Return nonland permanents with total mana value 6 or less",
                    targets: TargetPlan::Single(TargetSpec {
                        rule: TargetRule::Grouped {
                            base: &TargetRule::Object {
                                zone: TargetZone::Battlefield,
                                kinds: 0,
                                relation: -1,
                                other: false,
                                nonland: true,
                                tapped: false,
                                min_mana: 0,
                                max_mana: u32::MAX,
                            },
                            constraint: TargetGroupConstraint::TotalManaValueAtMost(6),
                        },
                        min: 0,
                        max: usize::MAX,
                    }),
                    program: &[Instruction::ReturnAllTargetsToHand],
                },
                SpellMode {
                    text: "Mill six and return up to two instants or sorceries",
                    targets: TargetPlan::NONE,
                    program: &[
                        Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(6)),
                        Instruction::ChooseObjects {
                            kind: EffectChoiceKind::ReturnUpToGraveyardToHand { kinds: 4 | 8 },
                            players: PlayerSet::Controller,
                            filter: SacrificeFilter {
                                kinds: 4 | 8,
                                keywords: Keywords::NONE,
                                nonland: false,
                                other: false,
                                source_only: false,
                                tokens: None,
                                subtype: None,
                                artifact_enchantment_or_token: false,
                            },
                            amount: 2,
                            optional_skip: Some(0),
                        },
                    ],
                },
            ])],
        },
    ],
    ..CardRules::EMPTY
};
