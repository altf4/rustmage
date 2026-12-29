pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE],
    )],
    ..CardRules::EMPTY
};
