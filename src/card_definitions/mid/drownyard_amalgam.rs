pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::mill(PlayerSet::Targeted, 3)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
