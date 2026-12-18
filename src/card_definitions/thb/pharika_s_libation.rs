const OPPONENT: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});

const fn sacrifice(kinds: u8) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::Sacrifice,
        players: PlayerSet::Targeted,
        filter: SacrificeFilter {
            kinds,
            keywords: Keywords::NONE,
            source_only: false,
            other: false,
            nonland: false,
            subtype: None,
            tokens: None,
            artifact_enchantment_or_token: false,
        },
        amount: 1,
        optional_skip: None,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent sacrifices a creature of their choice.",
            targets: OPPONENT,
            program: &[sacrifice(1)],
        },
        SpellMode {
            text: "Target opponent sacrifices an enchantment of their choice.",
            targets: OPPONENT,
            program: &[sacrifice(32)],
        },
    ]),
    ..CardRules::EMPTY
};
