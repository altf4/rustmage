// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseLifeFraction {
                players: PlayerSet::Each,
                fraction: LifeFraction::HalfRoundedUp,
            },
            Instruction::ChooseHalf {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::ANY,
                round_up: true,
            },
            Instruction::ChooseHalf {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND,
                    ..SacrificeFilter::ANY
                },
                round_up: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
