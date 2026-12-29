// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target nonartifact creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutKinds(ARTIFACT_KIND),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Return target artifact creature card with mana value 3 or less from your graveyard to the battlefield.",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ]),
    ..CardRules::EMPTY
};
