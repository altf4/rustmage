const CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    nonland: false,
    other: false,
    source_only: false,
    subtype: None,
    tokens: None,
    keywords: Keywords::NONE,
    artifact_enchantment_or_token: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: CREATURE,
                amount: 1,
                optional_skip: None,
            },
            Instruction::create_tokens(Card::from_catalogue_id(8982), 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeForGenericReductionBy(2),
            filter: CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
