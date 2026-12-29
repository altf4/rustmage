const BASE_MANA: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        BASE_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapXPermanents,
                    filter: SacrificeFilter::ARTIFACT,
                }),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::ChosenX,
                power: 1,
                toughness: 0,
            }],
            sorcery: true,
            ..BASE_MANA
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 5,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::create_tokens(Card(5309), 1)],
            ..BASE_MANA
        },
    ],
    ..CardRules::EMPTY
};
