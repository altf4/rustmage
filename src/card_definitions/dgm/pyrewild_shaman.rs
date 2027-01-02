pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::bloodrush(
        ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        &[Instruction::grow(Subject::Targets, 3, 1)],
    )],
    triggers: &[TriggeredAbility::graveyard_combat_damage(&[
        Instruction::may_pay_generic::<3>(1),
        Instruction::ReturnSourceToHand(TargetZone::Graveyard),
    ])],
    ..CardRules::EMPTY
};
