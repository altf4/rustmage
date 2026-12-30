pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::OpponentLandEntersAfterAnother,
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::EventPlayer,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
