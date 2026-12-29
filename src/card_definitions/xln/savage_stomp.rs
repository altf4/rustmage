// Direct typed rules from the pinned Oracle and XMage sources.
const REDUCTION: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::YOUR_CREATURE,
        predicate: &TargetPredicate::Subtype("Dinosaur"),
    },
    discount: ManaCost {
        colored: [0; 6],
        generic: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(REDUCTION)],
    }],
    ..CardRules::EMPTY
};
