pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Spore,
            amount: 1,
        }],
    }],

    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Spore), 3)),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(6979),
                amount: 1,
                tapped: false,
            }],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 0,
                        subtype: Some("Saproling"),
                        nonland: false,
                        keywords: Keywords::NONE,
                        source_only: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowPermanentGroup {
                filters: &[
                    BattlefieldFilter {
                        kinds: 1,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Fungus"),
                        max_mana: u32::MAX,
                    },
                    BattlefieldFilter {
                        kinds: 1,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Saproling"),
                        max_mana: u32::MAX,
                    },
                ],
                power: 1,
                toughness: 1,
            }],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
