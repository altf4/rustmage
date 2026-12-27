pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::ReturnToHand,
            Instruction::SelectGroup(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
