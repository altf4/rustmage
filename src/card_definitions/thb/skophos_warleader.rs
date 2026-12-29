pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(CREATURE_KIND),
                        CostMatch::Kinds(ENCHANTMENT_KIND),
                    ],
                },
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND | ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
        },
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::MENACE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
