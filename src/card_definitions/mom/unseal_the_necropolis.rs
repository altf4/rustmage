// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Each, 3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                    kinds: CREATURE_KIND,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(2),
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};
