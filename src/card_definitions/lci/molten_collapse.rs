// The combined mode keeps both target occurrences and resolves them in printed order.
const CREATURE_OR_PLANESWALKER: TargetSpec = TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER);
const SMALL_NONCREATURE: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::Object(ObjectTarget {
        nonland: true,
        max_mana: 1,
        ..ObjectTarget::ANY
    }),
    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature or planeswalker",
            targets: TargetPlan::Single(CREATURE_OR_PLANESWALKER),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target noncreature, nonland permanent with mana value 1 or less",
            targets: TargetPlan::Single(SMALL_NONCREATURE),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[CREATURE_OR_PLANESWALKER, SMALL_NONCREATURE]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    extras: &CardExtras {
        cast_mode_requirements: &[(2, StatValue::DescendedThisTurn)],
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
