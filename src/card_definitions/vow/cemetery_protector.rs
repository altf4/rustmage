pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::LinkRememberedExiledCards,
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(CastRelation::You),
            &[Instruction::create_tokens(Card(5254), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
