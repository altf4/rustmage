// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::GraveyardSubtype("Elf"),
        ..ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Green,
            2,
        ))])
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Behold,
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Elf"),
                ..SacrificeFilter::ANY
            },
        }),
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Green])],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
