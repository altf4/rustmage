const SACRIFICED: AmountValue = AmountValue::SacrificeCostManaValueWithBonus(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                })),
                ..ActivationCost::TAP
            },
            one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::BATTLE,
            ])),
            &[
                Instruction::damage_amount(SACRIFICED),
                Instruction::GainLife(PlayerSet::Controller, SACRIFICED),
            ],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
                &[
                    Instruction::PhyrexianActivationCost(ChoiceColor::Red),
                    Instruction::TransformSource,
                ],
            )
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
