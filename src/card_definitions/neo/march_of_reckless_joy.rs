pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::ChosenX,
            },
            Instruction::GrantLimitedExilePlays {
                limit: 2,
                next_turn: true,
                life_instead_of_mana: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::Red),
            filter: SacrificeFilter {
                kinds: 0,
                other: false,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
