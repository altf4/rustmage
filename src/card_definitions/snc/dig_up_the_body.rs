// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                    kinds: CREATURE_KIND,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
        ],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
