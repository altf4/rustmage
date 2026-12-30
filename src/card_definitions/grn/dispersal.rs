pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGreatestManaValueNonlandToHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11516)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
