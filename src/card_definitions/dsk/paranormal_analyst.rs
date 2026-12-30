pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouManifestDread,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnManifestGraveyardToHand,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    )],
    ..CardRules::EMPTY
};
