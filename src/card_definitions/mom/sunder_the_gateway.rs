const INCUBATE_TWO: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Remove an opposing artifact or enchantment and incubate",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 16 | 32,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Nontoken,
            }),
            program: &[Instruction::Destroy, INCUBATE_TWO],
        },
        SpellMode {
            text: "Incubate and turn a controlled Incubator creature-side up",
            targets: TargetPlan::NONE,
            program: &[
                INCUBATE_TWO,
                Instruction::ChoosePermanentToAttemptTransform(TransformationFilter {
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
                }),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
