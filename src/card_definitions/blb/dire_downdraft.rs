pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::OwnerLibrary]),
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
                        base: &TargetRule::CREATURE,
                        predicate: &TargetPredicate::Attacking,
                    },
                    TargetRule::Object(ObjectTarget {
                        kinds: CREATURE_KIND,
                        tapped: true,
                        ..ObjectTarget::ANY
                    }),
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
