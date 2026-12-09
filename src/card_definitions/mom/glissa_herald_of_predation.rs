const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Incubate twice",
                targets: TargetPlan::NONE,
                program: &[INCUBATE, INCUBATE],
            },
            SpellMode {
                text: "Transform controlled Incubators",
                targets: TargetPlan::NONE,
                program: &[Instruction::TransformPermanents(TransformationFilter {
                    permanents: BattlefieldFilter {
                        kinds: 0,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Incubator"),
                        max_mana: u32::MAX,
                    },
                    tokens_only: true,
                })],
            },
            SpellMode {
                text: "Grant first strike and deathtouch",
                targets: TargetPlan::NONE,
                program: &[Instruction::GrantPermanentGroupKeywords {
                    filters: &[BattlefieldFilter {
                        kinds: 0,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Phyrexian"),
                        max_mana: u32::MAX,
                    }],
                    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
