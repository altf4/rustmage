// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLUE | colors::GREEN }>(),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ReturnTappedCreature,
                        filter: SacrificeFilter::CREATURE,
                    }),
                    ..ActivationCost::mana(generic(2))
                },
                &[Instruction::PutHandSourceOntoBattlefield],
            )
        },
    ],
    ..CardRules::EMPTY
};
