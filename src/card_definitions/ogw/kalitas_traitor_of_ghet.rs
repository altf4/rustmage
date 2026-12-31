pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(
                Card::from_catalogue_id(5258),
            ),
        ),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::Subtype("Vampire"), CostMatch::Subtype("Zombie")],
                },
                filter: SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
