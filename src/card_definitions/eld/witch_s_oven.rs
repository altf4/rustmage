const FOOD: Card = Card::from_catalogue_id(5246);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 1,
                    other: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        // The sacrificed creature's last toughness selects a single creation event.
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::SacrificedToughness,
                minimum: 4,
                skip: 2,
            },
            Instruction::CreateTokens {
                token: FOOD,
                amount: 2,
                tapped: false,
            },
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: FOOD,
                amount: 1,
                tapped: false,
            },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
