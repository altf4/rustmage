const fn sacrifice(kinds: u8, tokens: Option<bool>) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::Sacrifice,
        players: PlayerSet::Opponent,
        filter: SacrificeFilter {
            kinds,
            nonland: false,
            other: false,
            keywords: Keywords::NONE,
            source_only: false,
            tokens,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
        amount: 1,
        optional_skip: None,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Each opponent sacrifices a nontoken creature of their choice.",
            targets: TargetPlan::NONE,
            program: &[sacrifice(1, Some(false))],
        },
        SpellMode {
            text: "Each opponent sacrifices a creature token of their choice.",
            targets: TargetPlan::NONE,
            program: &[sacrifice(1, Some(true))],
        },
        SpellMode {
            text: "Each opponent sacrifices a planeswalker of their choice.",
            targets: TargetPlan::NONE,
            program: &[sacrifice(64, None)],
        },
    ]),
    ..CardRules::EMPTY
};
