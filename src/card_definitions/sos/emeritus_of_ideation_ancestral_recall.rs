// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        prepared_spell: Some(Card(5359)),
        enters_prepared: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::attacks(&[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(8),
                optional_skip: Some(1),
            },
            Instruction::PrepareSource,
        ]),
    ],
    ..CardRules::EMPTY
};
