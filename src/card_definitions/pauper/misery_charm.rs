pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Cleric.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Cleric"),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Return target Cleric card from your graveyard to your hand.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Cleric"),
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Target player loses 2 life.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
    ]),
    ..CardRules::EMPTY
};
