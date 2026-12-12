pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 2)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Discard,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                other: false,
                subtype: None,
                tokens: None,
                artifact_enchantment_or_token: false,
            },
        }),
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
