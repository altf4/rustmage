// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(2),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::TAP
        },
        &[Instruction::PrepareSource],
    )],
    extras: &CardExtras {
        prepared_spell: Some(Card(5365)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
