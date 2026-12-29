const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent discards two cards.",
            targets: OPPONENT,
            program: &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Reveal the target opponent's hand and choose a nonland card for them to discard.",
            targets: OPPONENT,
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
