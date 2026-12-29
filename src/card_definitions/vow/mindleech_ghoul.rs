pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHand,
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
                filter: SacrificeFilter::ANY,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
