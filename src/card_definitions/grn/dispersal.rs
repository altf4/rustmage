pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGreatestManaValueNonlandToHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::Discard(PlayerSet::Opponent, 1),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11516)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
