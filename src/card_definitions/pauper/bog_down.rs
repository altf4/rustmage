pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::Discard(PlayerSet::Targeted, 3),
            Instruction::Skip(1),
            Instruction::Discard(PlayerSet::Targeted, 2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 0],
        }),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificePermanents(2),
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 2,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
