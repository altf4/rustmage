pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutHandLands {
                maximum: AmountValue::Stat(StatValue::ControllerHandSize),
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 8,
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                amount: 1,
                optional_skip: Some(1),
                filter: SacrificeFilter {
                    kinds: 0,
                    nonland: false,
                    other: false,
                    source_only: false,
                    subtype: None,
                    tokens: None,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
                },
            },
            Instruction::ReturnResolvingSpellToHand,
        ],
    ),
    ..CardRules::EMPTY
};
