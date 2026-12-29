// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::FilteredCost {
                            action: CostAction::Sacrifice,
                            any: &[CostMatch::Kinds(CREATURE_KIND), CostMatch::Token],
                        },
                        filter: SacrificeFilter {
                            other: true,
                            ..SacrificeFilter::ANY
                        },
                    }),
                    ..ActivationCost::mana(generic(2))
                },
                &[Instruction::draw(1)],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::gain_life(3)],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
