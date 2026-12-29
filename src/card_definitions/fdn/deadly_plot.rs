pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Return target Zombie creature card from your graveyard to the battlefield tapped.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                predicate: &TargetPredicate::Subtype("Zombie"),
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        },
    ]),
    ..CardRules::EMPTY
};
