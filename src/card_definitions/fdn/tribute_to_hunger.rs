// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: None,
            },
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::SacrificedToughness),
        ],
    ),
    ..CardRules::EMPTY
};
