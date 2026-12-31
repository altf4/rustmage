pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileControlled,
            players: PlayerSet::EventPlayer,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(2),
            optional_skip: None,
        }],
    )],
    ..CardRules::EMPTY
};
