pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature or planeswalker.",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Return target Zombie creature card from your graveyard to the battlefield tapped.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(1),
                predicate: &TargetPredicate::Subtype("Zombie"),
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        },
    ]),
    ..CardRules::EMPTY
};
