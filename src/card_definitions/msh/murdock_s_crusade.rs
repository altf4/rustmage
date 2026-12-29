// Directly authored from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature with toughness 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::ToughnessAtLeast(4),
            }),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Exile target enchantment with mana value 4 or greater.",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: ENCHANTMENT_KIND,
                min_mana: 4,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::ToughnessAtLeast(4),
                }),
                TargetSpec::one(TargetRule::Object(ObjectTarget {
                    kinds: ENCHANTMENT_KIND,
                    min_mana: 4,
                    ..ObjectTarget::ANY
                })),
            ]),
            program: &[
                Instruction::EXILE,
                Instruction::SelectGroup(1),
                Instruction::EXILE,
            ],
        },
    ]),
    extras: &CardExtras {
        teamwork: Some(TeamworkSpec {
            minimum: 4,
            paid_targets: None,
            normal_modes: 3,
            paid_modes: 4,
        }),
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
