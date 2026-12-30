// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CountersOnChosenPermanent {
                    kind: CounterKind::PlusOne,
                    amount: 2,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::grow_group(BattlefieldGroup::CREATURES, -4, -4),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11587)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
