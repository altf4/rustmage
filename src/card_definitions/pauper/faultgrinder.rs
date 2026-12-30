pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::LAND),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras::evoke(&[ManaCost::with_symbols(4, &[ChoiceColor::Red])]),
    ..CardRules::EMPTY
};
