pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target Zombie.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Zombie"),
            }),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Target opponent exiles two cards from their hand.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::exile_from_hand(PlayerSet::Targeted, 2)],
        },
    ]),
    ..CardRules::EMPTY
};
