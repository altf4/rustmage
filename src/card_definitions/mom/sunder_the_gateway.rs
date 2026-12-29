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
                base: &TargetRule::opposing_permanent(ARTIFACT_KIND | ENCHANTMENT_KIND),
                predicate: &TargetPredicate::Nontoken,
            }),
            program: &[Instruction::DESTROY, INCUBATE_TWO],
        },
        SpellMode {
            text: "Incubate and turn a controlled Incubator creature-side up",
            targets: TargetPlan::NONE,
            program: &[
                INCUBATE_TWO,
                Instruction::ChoosePermanentToAttemptTransform(TransformationFilter {
                    permanents: BattlefieldFilter {
                        subtype: Some("Incubator"),
                        ..BattlefieldFilter::YOURS
                    },
                    tokens_only: true,
                }),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
