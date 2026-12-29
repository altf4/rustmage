// Directly authored from the paired Oracle and pinned XMage sources.
const PERMANENT: TargetRule = TargetRule::PERMANENT;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Return your target creature card with mana value 4 or less tapped.",
                targets: one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    max_mana: 4,
                    ..ObjectTarget::YOUR_GRAVEYARD
                })),
                program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
            },
            SpellMode {
                text: "Exile target Skeleton, Spirit, or Zombie.",
                targets: one(TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &PERMANENT,
                        predicate: &TargetPredicate::Subtype("Skeleton"),
                    },
                    TargetRule::Filtered {
                        base: &PERMANENT,
                        predicate: &TargetPredicate::Subtype("Spirit"),
                    },
                    TargetRule::Filtered {
                        base: &PERMANENT,
                        predicate: &TargetPredicate::Subtype("Zombie"),
                    },
                ])),
                program: &[Instruction::EXILE],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
