pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledPermanentPlusOneCountersPlaced,
        &[
            Instruction::may_pay_generic::<1>(1),
            Instruction::create_tokens(Card::from_catalogue_id(5487), 1),
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)),
        one(TargetRule::Union(&[
            TargetRule::PERMANENT,
            TargetRule::PLAYER,
        ])),
        &[Instruction::ChooseTargetExistingCounterKindToPut],
    )],
    ..CardRules::EMPTY
};
