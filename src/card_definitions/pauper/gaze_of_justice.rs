pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Exile]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::TapPermanents(3),
                any: &[CostMatch::Color(ChoiceColor::White)],
            },
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        flashback_cost: Some(ManaCost {
            generic: 5,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
