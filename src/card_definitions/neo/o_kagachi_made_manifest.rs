pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(
                    SearchFilter::Nonland,
                ),
                players: PlayerSet::EventPlayer,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::RememberedCount,
                power: 1,
                toughness: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
