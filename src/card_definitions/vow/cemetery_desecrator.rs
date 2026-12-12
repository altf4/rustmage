pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        other: true,
                        subtype: None,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::ReflexiveForChosenGraveyardExile { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::Modal(&[
                SpellMode {
                    text: "Remove X counters from target permanent.",
                    targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 0,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    })),
                    program: &[Instruction::RemoveTargetCountersEqualToReflexiveValue],
                },
                SpellMode {
                    text: "Target creature an opponent controls gets -X/-X.",
                    targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1,
                        relation: 1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    })),
                    program: &[Instruction::GrowScaled {
                        subject: Subject::Targets,
                        amount: AmountValue::ReflexiveTargetLimit,
                        power: -1,
                        toughness: -1,
                    }],
                },
            ])],
        },
    ],
    ..CardRules::EMPTY
};
