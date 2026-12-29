pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to the battlefield.",
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
        SpellMode {
            text: "Destroy target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
