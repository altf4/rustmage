// Complete pinned Oracle and XMage behavior, with card-specific outcome evidence.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Mount"),
                    },
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(0),
                        predicate: &TargetPredicate::Subtype("Vehicle"),
                    },
                ]),
                discount: ManaCost {
                    colored: [0, 0, 0, 0, 0, 0],
                    generic: 1,
                },
            },
        )],
    }],
    ..CardRules::EMPTY
};
