// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target Villain card from your graveyard to your hand.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Villain"),
            }),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Return target Hero card from your graveyard to your hand.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Hero"),
            }),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Subtype("Villain"),
                }),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Subtype("Hero"),
                }),
            ]),
            program: &[
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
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
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
