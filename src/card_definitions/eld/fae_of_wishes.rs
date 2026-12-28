pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardCards(printed_nonzero!(2)),
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        adventure_identity: Some("Fae of Wishes // Granted"),
        adventure_spell: Some(Card::from_catalogue_id(10402)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
