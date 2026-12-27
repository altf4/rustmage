// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ALL: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseHalfLifeRoundedUp(PlayerSet::Each),
            Instruction::ChooseHalfRoundedUp {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Discard,
                filter: ALL,
            },
            Instruction::ChooseHalfRoundedUp {
                players: PlayerSet::Each,
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter { kinds: 1, ..ALL },
            },
        ],
    ),
    ..CardRules::EMPTY
};
