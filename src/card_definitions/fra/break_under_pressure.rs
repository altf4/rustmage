// Direct Oracle and pinned XMage behavior; gated pending rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeGreatestManaValue,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    kinds: 65,
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
