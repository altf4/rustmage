const SMALL: TargetRule = TargetRule::Union(&[
    TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::PowerAtMost(1),
    },
    TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::ToughnessAtMost(1),
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature with power or toughness 1 or less",
            targets: one(SMALL),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Counter a sorcery spell",
            targets: one(TargetRule::spell(SORCERY_KIND)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Create an Eldrazi Scion",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(15990),
                1,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
