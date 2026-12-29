pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a 2/2 black Zombie creature token.",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
        },
        SpellMode {
            text: "Destroy target nonartifact, nonblack creature. It can't be regenerated.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::WithoutColors(4),
                },
                predicate: &TargetPredicate::WithoutKinds(ARTIFACT_KIND),
            }),
            program: &[Instruction::DESTROY_WITHOUT_REGENERATION],
        },
    ]),
    ..CardRules::EMPTY
};
