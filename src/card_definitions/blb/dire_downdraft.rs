pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &TargetRule::CREATURE,
                        predicate: &TargetPredicate::Attacking,
                    },
                    TargetRule::Object(ObjectTarget {
                        kinds: CREATURE_KIND,
                        tapped: true,
                        ..ObjectTarget::ANY
                    }),
                ]),
                discount: generic(1),
            },
        )],
    }],
    ..CardRules::EMPTY
};
