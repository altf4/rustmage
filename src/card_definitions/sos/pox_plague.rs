// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseLifeFraction {
                players: PlayerSet::Each,
                fraction: LifeFraction::HalfRoundedDown,
            },
            Instruction::ChooseHalf {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::ANY,
                round_up: false,
            },
            Instruction::ChooseHalf {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter::ANY,
                round_up: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
