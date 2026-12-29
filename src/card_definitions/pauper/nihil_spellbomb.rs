pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Black]),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::PLAYER),
        &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    )],
    ..CardRules::EMPTY
};
