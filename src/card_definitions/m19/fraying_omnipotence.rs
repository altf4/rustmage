// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseHalfLifeRoundedUp(PlayerSet::Each),
            Instruction::ChooseHalfRoundedUp {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::ANY,
            },
            Instruction::ChooseHalfRoundedUp {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND,
                    ..SacrificeFilter::ANY
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
