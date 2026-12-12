pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::NamedCount {
                    filter: CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: false,
                    },
                    name: "Keimi",
                },
                minimum: None,
                maximum: Some(0),
            },
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Enchantment,
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(7503),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            alternatives: &[ManaCost {
                generic: 1,
                colored: [0, 0, 0, 0, 1, 0],
            }],
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Subtype("Frog"),
        }),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
            },
        ],
        guard: ActivationGuard::Always,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
